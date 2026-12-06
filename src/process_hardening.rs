use anyhow::{anyhow, Result};
use std::{path::Path, process::{Child, Command}};

pub struct ClientProcess { pid: u32, child: Option<Child>, #[cfg(windows)] handle: Option<isize> }
impl ClientProcess {
    pub fn from_child(child: Child) -> Self { Self { pid: child.id(), child: Some(child), #[cfg(windows)] handle: None } }
    pub fn id(&self) -> u32 { self.pid }
    pub fn wait(&mut self) -> Result<String> {
        if let Some(child) = self.child.as_mut() { return Ok(child.wait()?.to_string()); }
        #[cfg(windows)] {
            if let Some(handle) = self.handle.take() {
                unsafe {
                    WaitForSingleObject(handle as Handle, INFINITE);
                    let mut code = 0u32;
                    if GetExitCodeProcess(handle as Handle, &mut code) == 0 { CloseHandle(handle as Handle); return Err(anyhow!("Could not read the client exit code")); }
                    CloseHandle(handle as Handle);
                    return Ok(format!("exit code {code}"));
                }
            }
        }
        Ok("process ended".into())
    }
}

#[cfg(windows)]
impl Drop for ClientProcess { fn drop(&mut self) { if let Some(handle) = self.handle.take() { unsafe { CloseHandle(handle as Handle); } } } }

pub fn start(exe: &Path, args: &[String], working_dir: &Path, log: impl Fn(&str)) -> Result<Option<ClientProcess>> {
    #[cfg(windows)] { return windows::start(exe, args, working_dir, log); }
    #[cfg(not(windows))] { let _ = (exe, args, working_dir, log); Ok(None) }
}

#[cfg(windows)]
type Handle = *mut std::ffi::c_void;
#[cfg(windows)]
const INFINITE: u32 = 0xFFFF_FFFF;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn InitializeProcThreadAttributeList(list: *mut std::ffi::c_void, count: u32, flags: u32, size: *mut usize) -> i32;
    fn UpdateProcThreadAttribute(list: *mut std::ffi::c_void, flags: u32, attribute: usize, value: *mut std::ffi::c_void, size: usize, previous: *mut std::ffi::c_void, returned: *mut usize) -> i32;
    fn DeleteProcThreadAttributeList(list: *mut std::ffi::c_void);
    fn CreateProcessW(app: *const u16, command: *mut u16, process_attrs: *mut std::ffi::c_void, thread_attrs: *mut std::ffi::c_void, inherit: i32, flags: u32, env: *mut std::ffi::c_void, cwd: *const u16, startup: *mut StartupInfoEx, info: *mut ProcessInfo) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(handle: Handle, code: *mut u32) -> i32;
}

#[cfg(windows)]
#[repr(C)] struct StartupInfo { cb: u32, reserved: *mut u16, desktop: *mut u16, title: *mut u16, x: u32, y: u32, x_size: u32, y_size: u32, x_chars: u32, y_chars: u32, fill: u32, flags: u32, show: u16, reserved2_size: u16, reserved2: *mut u8, stdin: Handle, stdout: Handle, stderr: Handle }
#[cfg(windows)]
#[repr(C)] struct StartupInfoEx { startup: StartupInfo, attributes: *mut std::ffi::c_void }
#[cfg(windows)]
#[repr(C)] struct ProcessInfo { process: Handle, thread: Handle, process_id: u32, thread_id: u32 }

#[cfg(windows)]
mod windows {
    use super::*;
    use std::{ffi::OsStr, os::windows::ffi::OsStrExt, ptr};
    const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
    const CREATE_UNICODE_ENVIRONMENT: u32 = 0x0000_0400;
    const PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY: usize = 0x0002_0007;
    const EXTENSION_POINT_DISABLE_ALWAYS_ON: u64 = 1u64 << 32;

    fn wide(value: &OsStr) -> Vec<u16> { value.encode_wide().chain(std::iter::once(0)).collect() }
    fn quote(value: &str) -> String {
        if !value.is_empty() && !value.chars().any(|c| c.is_whitespace() || c == '"') { return value.to_owned(); }
        let mut out = String::from("\""); let mut slashes = 0;
        for ch in value.chars() { if ch == '\\' { slashes += 1; } else if ch == '"' { out.push_str(&"\\".repeat(slashes * 2 + 1)); out.push('"'); slashes = 0; } else { out.push_str(&"\\".repeat(slashes)); slashes = 0; out.push(ch); } }
        out.push_str(&"\\".repeat(slashes * 2)); out.push('"'); out
    }

    pub fn start(exe: &Path, args: &[String], cwd: &Path, log: impl Fn(&str)) -> Result<Option<ClientProcess>> {
        unsafe {
            let mut bytes = 0usize;
            InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut bytes);
            if bytes == 0 { log("Process mitigation attributes are unavailable"); return Ok(None); }
            let mut storage = vec![0usize; (bytes + std::mem::size_of::<usize>() - 1) / std::mem::size_of::<usize>()];
            let list = storage.as_mut_ptr() as *mut std::ffi::c_void;
            if InitializeProcThreadAttributeList(list, 1, 0, &mut bytes) == 0 { log("Could not initialize process mitigation attributes"); return Ok(None); }
            let mut policy = EXTENSION_POINT_DISABLE_ALWAYS_ON;
            if UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &mut policy as *mut _ as *mut _, 8, ptr::null_mut(), ptr::null_mut()) == 0 {
                DeleteProcThreadAttributeList(list); log("Could not apply process mitigation policy"); return Ok(None);
            }
            let exe_w = wide(exe.as_os_str()); let cwd_w = wide(cwd.as_os_str());
            let mut command = quote(&exe.to_string_lossy());
            for arg in args { command.push(' '); command.push_str(&quote(arg)); }
            let mut command_w: Vec<u16> = OsStr::new(&command).encode_wide().chain(std::iter::once(0)).collect();
            let mut startup: StartupInfoEx = std::mem::zeroed();
            startup.startup.cb = std::mem::size_of::<StartupInfoEx>() as u32;
            startup.attributes = list;
            let mut info: ProcessInfo = std::mem::zeroed();
            let ok = CreateProcessW(exe_w.as_ptr(), command_w.as_mut_ptr(), ptr::null_mut(), ptr::null_mut(), 0,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT, ptr::null_mut(), cwd_w.as_ptr(), &mut startup, &mut info);
            DeleteProcThreadAttributeList(list);
            if ok == 0 { log("CreateProcessW with mitigation policy failed; standard launch will be used"); return Ok(None); }
            CloseHandle(info.thread);
            log(&format!("Client started with extension-point injection disabled (pid {})", info.process_id));
            Ok(Some(ClientProcess { pid: info.process_id, child: None, handle: Some(info.process as isize) }))
        }
    }
}
