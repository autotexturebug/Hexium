use std::{path::PathBuf, thread, time::Duration};

pub fn start(pid: u32, root: PathBuf) {
    if pid == 0 { return; }
    thread::spawn(move || {
        #[cfg(windows)] if let Err(error) = windows::run(pid, &root) { crate::launcher::write_log(&root, &format!("FPS unlocker stopped: {error}")); }
        #[cfg(not(windows))] let _ = (pid, root);
    });
}

#[cfg(windows)]
mod windows {
    use std::{ffi::c_void, path::Path, ptr, thread, time::Duration};
    type Handle = *mut c_void;
    const PROCESS_VM_OPERATION: u32 = 0x0008;
    const PROCESS_VM_READ: u32 = 0x0010;
    const PROCESS_VM_WRITE: u32 = 0x0020;
    const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
    const MEM_COMMIT: u32 = 0x1000;
    const MEM_PRIVATE: u32 = 0x20000;
    const PAGE_READWRITE: u32 = 0x04;
    const PAGE_GUARD: u32 = 0x100;
    const MAX_CHUNK: usize = 32 * 1024 * 1024;
    #[repr(C)] struct MemoryBasicInformation { base: *mut c_void, allocation_base: *mut c_void, allocation_protect: u32, region_size: usize, state: u32, protect: u32, kind: u32 }
    #[repr(C)] struct SystemInfo { architecture: u16, reserved: u16, page_size: u32, min_address: *mut c_void, max_address: *mut c_void, active_mask: usize, processors: u32, processor_type: u32, allocation_granularity: u32, level: u16, revision: u16 }
    #[link(name="kernel32")] extern "system" {
        fn OpenProcess(access:u32, inherit:i32, pid:u32)->Handle; fn CloseHandle(handle:Handle)->i32;
        fn VirtualQueryEx(process:Handle,address:*const c_void,info:*mut MemoryBasicInformation,length:usize)->usize;
        fn ReadProcessMemory(process:Handle,address:*const c_void,buffer:*mut c_void,size:usize,read:*mut usize)->i32;
        fn WriteProcessMemory(process:Handle,address:*mut c_void,buffer:*const c_void,size:usize,written:*mut usize)->i32;
        fn GetSystemInfo(info:*mut SystemInfo); fn WaitForSingleObject(handle:Handle,millis:u32)->u32;
    }
    fn log(root:&Path,msg:&str){crate::launcher::write_log(root,msg)}
    fn still_locked(handle:Handle,address:usize)->bool { unsafe { let mut value=0f64; let mut read=0; ReadProcessMemory(handle,address as *const _,&mut value as *mut _ as *mut _,8,&mut read)!=0 && read==8 && value.to_bits()==(1.0f64/60.0).to_bits() } }
    fn scan(handle:Handle,exact:bool)->Vec<usize>{
        unsafe {
            let mut sys:SystemInfo=std::mem::zeroed(); GetSystemInfo(&mut sys);
            let mut address=sys.min_address as usize; let max=sys.max_address as usize; let mut found=Vec::new();
            let mut buffer=vec![0u8;MAX_CHUNK];
            while address<max {
                let mut info:MemoryBasicInformation=std::mem::zeroed();
                if VirtualQueryEx(handle,address as *const _,&mut info,std::mem::size_of::<MemoryBasicInformation>())==0 {break;}
                let size=info.region_size; if size==0 {break;}
                if info.state==MEM_COMMIT && info.kind==MEM_PRIVATE && info.protect&PAGE_READWRITE!=0 && info.protect&PAGE_GUARD==0 {
                    let base=info.base as usize; let mut offset=0usize;
                    while offset<size {
                        let chunk=(size-offset).min(MAX_CHUNK); let mut read=0usize;
                        if ReadProcessMemory(handle,(base+offset) as *const _,buffer.as_mut_ptr() as *mut _,chunk,&mut read)!=0 {
                            let start=(8-((base+offset)%8))%8;
                            let locked=(1.0f64/60.0).to_bits().to_le_bytes();
                            let fallback=1.0f64/60.0;
                            for i in (start..read.saturating_sub(7)).step_by(8) {
                                let candidate=if exact {u64::from_le_bytes(buffer[i..i+8].try_into().unwrap())==u64::from_le_bytes(locked)} else {let value=f64::from_le_bytes(buffer[i..i+8].try_into().unwrap());(value-fallback).abs()<1e-10};
                                if candidate {found.push(base+offset+i); if found.len()>48{return found;} }
                            }
                        }
                        offset+=chunk;
                    }
                }
                address=(info.base as usize).saturating_add(size); if address==0 {break;}
            }
            found
        }
    }
    pub fn run(pid:u32,root:&Path)->anyhow::Result<()> {
        unsafe {
            let handle=OpenProcess(PROCESS_VM_OPERATION|PROCESS_VM_READ|PROCESS_VM_WRITE|PROCESS_QUERY_INFORMATION|0x00100000,0,pid);
            if handle.is_null(){log(root,"FPS unlocker could not open the client process");return Ok(());}
            let result=(||{
                let replacement=(1.0f64/1000.0).to_le_bytes(); let mut patched=Vec::new();
                for delay in [3500u64,3000,4000] {
                    thread::sleep(Duration::from_millis(delay));
                    if WaitForSingleObject(handle,0)==0 {return Ok(());}
                    let mut candidates=scan(handle,true); if candidates.is_empty(){candidates=scan(handle,false);}
                    if candidates.len()>48 {log(root,&format!("FPS unlocker found {} unexpected matches; no memory was changed",candidates.len()));return Ok(());}
                    for address in candidates { if still_locked(handle,address) {let mut written=0; if WriteProcessMemory(handle,address as *mut _,replacement.as_ptr() as *const _,8,&mut written)!=0 && written==8 {patched.push(address);} } }
                    if !patched.is_empty(){break;}
                }
                if patched.is_empty(){log(root,"FPS unlocker could not locate the frame delay; client remains at its default frame rate");return Ok(());}
                log(root,&format!("FPS unlocker set a 1000 FPS frame delay at {} address(es)",patched.len()));
                let mut reapplied=0;
                for _ in 0..24 {thread::sleep(Duration::from_secs(5));if WaitForSingleObject(handle,0)==0 {break;} for address in &patched {if still_locked(handle,*address){let mut written=0;if WriteProcessMemory(handle,*address as *mut _,replacement.as_ptr() as *const _,8,&mut written)!=0&&written==8{reapplied+=1;}}}}
                if reapplied>0 {log(root,&format!("FPS unlocker maintained the frame delay {reapplied} time(s)"));}
                Ok(())
            })(); CloseHandle(handle); result
        }
    }
}
