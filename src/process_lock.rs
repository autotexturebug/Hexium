use anyhow::{bail,Result};
use std::time::Duration;

pub struct Guard {
    #[cfg(windows)] handle: isize,
}

pub fn acquire(name:&str,timeout:Duration)->Result<Guard>{
    #[cfg(windows)]{
        use std::{ffi::c_void,os::windows::ffi::OsStrExt,ptr};
        #[link(name="kernel32")]extern "system"{fn CreateMutexW(attributes:*mut c_void,initial_owner:i32,name:*const u16)->*mut c_void;fn WaitForSingleObject(handle:*mut c_void,millis:u32)->u32;fn ReleaseMutex(handle:*mut c_void)->i32;fn CloseHandle(handle:*mut c_void)->i32;}
        let wide:Vec<u16>=std::ffi::OsStr::new(name).encode_wide().chain(std::iter::once(0)).collect();
        unsafe{
            let handle=CreateMutexW(ptr::null_mut(),0,wide.as_ptr());
            if handle.is_null(){bail!("Could not create the Hexium operation lock");}
            let wait=WaitForSingleObject(handle,timeout.as_millis().min(u32::MAX as u128) as u32);
            if wait!=0&&wait!=0x80{CloseHandle(handle);bail!("Another Hexium process is already performing this operation");}
            Ok(Guard{handle:handle as isize})
        }
    }
    #[cfg(not(windows))]{let _=(name,timeout);Ok(Guard{})}
}

#[cfg(windows)]
impl Drop for Guard{fn drop(&mut self){use std::ffi::c_void;#[link(name="kernel32")]extern "system"{fn ReleaseMutex(handle:*mut c_void)->i32;fn CloseHandle(handle:*mut c_void)->i32;}unsafe{let handle=self.handle as *mut c_void;ReleaseMutex(handle);CloseHandle(handle);}}}
