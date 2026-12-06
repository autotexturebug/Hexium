use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs::{self,File}, io::{Read,Write}, path::{Path, PathBuf}, process::Command, time::Duration};
use crate::config::{LAUNCHER_VERSION, SITE};

#[derive(Deserialize)] struct Manifest { version:String, url:String, sha256:String, size:u64 }

pub fn install_launcher_copy(root:&Path)->Result<PathBuf>{
    fs::create_dir_all(root)?;
    let source=std::env::current_exe().context("Could not locate the running launcher")?;
    let target=root.join("HexiumLauncher.exe");
    let same_file=target.exists()&&fs::canonicalize(&source).ok()==fs::canonicalize(&target).ok();
    if !same_file {fs::copy(&source,&target).context("Could not install the launcher into LocalAppData")?;}
    let a=hash(&source)?;let b=hash(&target)?;if a!=b{bail!("Installed launcher copy failed verification");}
    Ok(target)
}

pub fn try_start_update(root:&Path,resume_url:&str)->Result<bool>{
    let client=crate::config::http_client(Duration::from_secs(15),&format!("HexiumLauncher/{LAUNCHER_VERSION}"))?;
    let manifest:Manifest=client.get(format!("{SITE}/downloads/launcher-manifest.json?t={}",now())).send()?.error_for_status()?.json()?;
    if manifest.version.trim().is_empty()||manifest.sha256.len()!=64||manifest.size==0||manifest.size>300*1024*1024{bail!("The launcher update manifest is invalid");}
    if !manifest.url.starts_with("https://hexium.wtf/"){bail!("The launcher update URL is not an approved Hexium URL");}
    let current=semver::Version::parse(LAUNCHER_VERSION)?;let available=semver::Version::parse(manifest.version.trim())?;
    if available<=current{return Ok(false);}
    let updates=root.join("Updates");fs::create_dir_all(&updates)?;
    let download=updates.join(format!("HexiumLauncher-Update-{}.exe",manifest.version));
    let staging=download.with_extension("exe.part");
    if staging.exists(){fs::remove_file(&staging)?;}
    let download_client=crate::config::http_client(Duration::from_secs(600),&format!("HexiumLauncher/{LAUNCHER_VERSION}"))?;
    let mut response=download_client.get(&manifest.url).send()?.error_for_status()?;
    if response.content_length().is_some_and(|length|length!=manifest.size){bail!("Launcher update size did not match its manifest");}
    let mut file=File::create(&staging)?;
    let mut limited=response.take(manifest.size+1);
    std::io::copy(&mut limited,&mut file)?;file.flush()?;drop(file);
    if fs::metadata(&staging)?.len()!=manifest.size{let _=fs::remove_file(&staging);bail!("Launcher update size did not match its manifest");}
    let digest=hash(&staging)?;if !digest.eq_ignore_ascii_case(&manifest.sha256){let _=fs::remove_file(&staging);bail!("Launcher update failed SHA-256 verification");}
    if download.exists(){fs::remove_file(&download)?;}
    fs::rename(&staging,&download)?;
    let target=root.join("HexiumLauncher.exe");
    let current_pid=std::process::id();
    Command::new(&download).arg("--apply-update").arg(current_pid.to_string()).arg(&target).arg(&manifest.sha256).arg(resume_url).spawn().context("Could not start the verified launcher updater")?;
    Ok(true)
}

pub fn apply_update(args:&[String])->Result<bool>{
    if args.first().map(String::as_str)!=Some("--apply-update"){return Ok(false);}
    if args.len()<5{bail!("Updater arguments were incomplete");}
    let old_pid=args[1].parse::<u32>().context("Invalid previous launcher process ID")?;
    let target=PathBuf::from(&args[2]);
    let root=crate::config::data_dir()?;
    if fs::symlink_metadata(&target).map(|meta|meta.file_type().is_symlink()).unwrap_or(false){bail!("Updater target cannot be a filesystem link");}
    let expected=fs::canonicalize(root.join("HexiumLauncher.exe")).unwrap_or(root.join("HexiumLauncher.exe"));
    let supplied=fs::canonicalize(&target).unwrap_or(target.clone());
    if supplied!=expected{bail!("Updater target is not the installed Hexium launcher path");}
    let source=std::env::current_exe()?;
    if !hash(&source)?.eq_ignore_ascii_case(&args[3]){bail!("Downloaded launcher failed its integrity check");}
    wait_for_pid(old_pid)?;
    fs::create_dir_all(&root)?;
    fs::copy(&source,&target).context("Could not replace the installed launcher")?;
    if !hash(&target)?.eq_ignore_ascii_case(&args[3]){bail!("Installed launcher did not match the verified update");}
    let mut command=Command::new(&target);if !args[4].trim().is_empty(){command.arg(&args[4]);}command.spawn().context("Could not restart the updated launcher")?;
    Ok(true)
}

fn wait_for_pid(pid:u32)->Result<()>{
    #[cfg(windows)]{use std::{ffi::c_void,thread,time::Duration};#[link(name="kernel32")]extern "system"{fn OpenProcess(a:u32,i:i32,p:u32)->*mut c_void;fn WaitForSingleObject(h:*mut c_void,t:u32)->u32;fn CloseHandle(h:*mut c_void)->i32;}unsafe{let h=OpenProcess(0x00100000,0,pid);if h.is_null(){return Ok(());}let result=WaitForSingleObject(h,30000);CloseHandle(h);if result!=0{bail!("Previous launcher did not close within 30 seconds");}}}
    #[cfg(not(windows))]{let _=pid;std::thread::sleep(Duration::from_millis(100));}
    Ok(())
}
fn hash(path:&Path)->Result<String>{let mut file=File::open(path)?;let mut hasher=Sha256::new();let mut buffer=[0u8;65536];loop{let count=file.read(&mut buffer)?;if count==0{break;}hasher.update(&buffer[..count]);}Ok(hex::encode(hasher.finalize()))}
fn now()->u64{std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|v|v.as_secs()).unwrap_or(0)}
