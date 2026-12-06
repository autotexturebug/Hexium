use std::{path::PathBuf, thread, time::Duration};

pub fn start(pid:u32,version:&str,root:PathBuf){
    if pid==0 || !version.to_ascii_lowercase().contains("2021"){return;}
    thread::spawn(move||{
        #[cfg(windows)] if let Err(error)=windows::run(pid,&root){crate::launcher::write_log(&root,&format!("Client key resign was skipped: {error}"));}
        #[cfg(not(windows))] let _=(pid,root);
    });
}

#[cfg(windows)]
mod windows {
    use std::{collections::HashSet,ffi::c_void,path::Path,thread,time::{Duration,Instant}};
    type Handle=*mut c_void;
    const VM_OPERATION:u32=8;const VM_READ:u32=0x10;const VM_WRITE:u32=0x20;const QUERY:u32=0x400;
    const MEM_COMMIT:u32=0x1000;const PAGE_GUARD:u32=0x100;const PAGE_NOACCESS:u32=1;const PAGE_READWRITE:u32=4;
    const PREFIXES:[&str;3]=["MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAsI9zRp2OSccqdFx2","MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAupANB3EbN9hFHHUj","MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAzjPRQo9jc/DsEVxo"];
    const KEY:&str="-----BEGIN PUBLIC KEY-----\nMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAz0IILqUPdihAVc7fiz3d\nKjOuHe5swF37bNi83hyEetamTtnvNrT9f2c8gNAH9ONPIbWIknd4eCnM3jf/MsW9\nmsVXCO19UC68AequZ6lEjfOOPfPjHM1rFUGb9/kT1gWlMewoXkg2h6oDo+oFI5QL\noLKVRAF+3Dn1KBO4Y7fIDS1xNLpPBQeG7JW8tlZkduK0ZkRWy6LXTS/AhPYTxyzY\n06ztC7SV26vKUmhypasvIC4kOBnC+O0fH/3blpEIWT6He2vY+kIUd8AFge+fMcsn\nlv78eF2GSFQBZrxla1NoUm+OigwfaOwvmLBdHeLxhom9mrW8GqQq3OiWsI9ssp27\n8QIDAQAB\n-----END PUBLIC KEY-----";
    const BEGIN:&[u8]=b"-----BEGIN PUBLIC KEY-----";
    #[repr(C)]struct Mbi{base:*mut c_void,allocation:*mut c_void,allocation_protect:u32,region_size:usize,state:u32,protect:u32,kind:u32}
    #[link(name="kernel32")]extern "system"{fn OpenProcess(a:u32,i:i32,p:u32)->Handle;fn CloseHandle(h:Handle)->i32;fn VirtualQueryEx(p:Handle,a:*const c_void,m:*mut Mbi,l:usize)->usize;fn ReadProcessMemory(p:Handle,a:*const c_void,b:*mut c_void,s:usize,r:*mut usize)->i32;fn WriteProcessMemory(p:Handle,a:*mut c_void,b:*const c_void,s:usize,w:*mut usize)->i32;fn VirtualProtectEx(p:Handle,a:*mut c_void,s:usize,n:u32,o:*mut u32)->i32;fn WaitForSingleObject(h:Handle,t:u32)->u32;}
    fn index(hay:&[u8],needle:&[u8])->Option<usize>{hay.windows(needle.len()).position(|w|w==needle)}
    fn patch(handle:Handle,address:usize,bytes:&[u8])->bool{unsafe{let mut old=0;if VirtualProtectEx(handle,address as *mut _,bytes.len(),PAGE_READWRITE,&mut old)==0{return false;}let mut written=0;let ok=WriteProcessMemory(handle,address as *mut _,bytes.as_ptr() as *const _,bytes.len(),&mut written)!=0&&written==bytes.len();let mut ignored=0;VirtualProtectEx(handle,address as *mut _,bytes.len(),old,&mut ignored);ok}}
    fn scan(handle:Handle,done:&mut HashSet<usize>,root:&Path){unsafe{
        let mut address=0x10000usize;let max=0x7fff0000usize;let prefixes:Vec<Vec<u8>>=PREFIXES.iter().map(|s|s.as_bytes().to_vec()).collect();let key=KEY.as_bytes();
        while address<max&&done.len()<prefixes.len(){let mut region:Mbi=std::mem::zeroed();if VirtualQueryEx(handle,address as *const _,&mut region,std::mem::size_of::<Mbi>())==0{break;}let base=region.base as usize;let size=region.region_size;if size==0{break;}
            if region.state==MEM_COMMIT&&region.protect&PAGE_GUARD==0&&region.protect&PAGE_NOACCESS==0&&size<=64*1024*1024{let mut buffer=vec![0u8;size];let mut read=0;if ReadProcessMemory(handle,region.base,buffer.as_mut_ptr() as *mut _,size,&mut read)!=0&&read>0{buffer.truncate(read);for (idx,prefix) in prefixes.iter().enumerate(){if done.contains(&idx){continue;}if let Some(at)=index(&buffer,prefix){if let Some(begin)=buffer[..=at].windows(BEGIN.len()).rposition(|w|w==BEGIN){if patch(handle,base+begin,key){done.insert(idx);crate::launcher::write_log(root,&format!("Client key {idx} was re-signed to Hexium"));}}}}}}
            address=base.saturating_add(size);if address==0{break;}
        }
    }}
    pub fn run(pid:u32,root:&Path)->anyhow::Result<()>{unsafe{let handle=OpenProcess(VM_OPERATION|VM_READ|VM_WRITE|QUERY|0x00100000,0,pid);if handle.is_null(){crate::launcher::write_log(root,"Client key resign could not open the 2021 process");return Ok(());}let result=(||{let started=Instant::now();let mut done=HashSet::new();for delay in [1500,2000,2500,3000,4000,5000]{if started.elapsed()>Duration::from_secs(15)||WaitForSingleObject(handle,0)==0{break;}thread::sleep(Duration::from_millis(delay));if started.elapsed()>Duration::from_secs(15){break;}scan(handle,&mut done,root);if done.len()==PREFIXES.len(){break;}}crate::launcher::write_log(root,&format!("Client key resign completed: {}/{} keys",done.len(),PREFIXES.len()));Ok(())})();CloseHandle(handle);result}}
}
