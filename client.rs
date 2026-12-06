use anyhow::{anyhow, bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{Read, Write}, path::{Path, PathBuf}, process::{Child, Command}, thread, time::Duration};
use zip::ZipArchive;
use crate::protocol::LaunchRequest;

pub const SITE: &str = "https://hexium.wtf";
pub const SETTINGS_SITE: &str = "https://www.hexium.wtf";
pub const LEGACY_SITE: &str = "http://www.hexium.wtf";
#[derive(Clone)] pub struct Profile { pub year: String, pub dir: &'static str, pub archive: &'static str, pub exe: &'static str, pub url: &'static str, pub archive_sha: &'static str, pub exe_sha: &'static str, pub version: &'static str, pub display: &'static str }
pub fn profile(year: &str) -> Profile { match year {
"2021" => Profile{year:year.into(),dir:"HexiumPlayer2021",archive:"HexiumPlayer2021.zip",exe:"HexiumPlayer2021.exe",url:"https://hexium.wtf/downloads/HexiumPlayer2021-v17.zip?v=a0ad514093b17adb",archive_sha:"a0ad514093b17adb398c71be460443e5044aa4cda50629a090a702b1f8a0dda3",exe_sha:"e90338fcedc11f9d8faea5e616672e94b371fd068d3e43f65fc1a683c21c0d0c",version:"2021M-hexium-v18",display:"Hexium 2021 Client"},
"2018" => Profile{year:year.into(),dir:"HexiumPlayer2018",archive:"HexiumPlayer2018.zip",exe:"HexiumPlayer2018.exe",url:"https://hexium.wtf/downloads/HexiumPlayer2018.zip?v=e435d67f65afef58",archive_sha:"e435d67f65afef58d091419016f14a7697e802ebab2b8c1b260068f2b3801d2b",exe_sha:"1cef2ee8109d0bcf7316e872e430db923ba7d84ce20351e6aece8dde5fdd1325",version:"2018-hexium-v2",display:"Hexium 2018 Client"},
"2016" => Profile{year:year.into(),dir:"HexiumPlayer2016",archive:"HexiumPlayer2016.zip",exe:"HexiumPlayer2016.exe",url:"https://hexium.wtf/downloads/HexiumPlayer2016-v2.zip?v=fad404e0b70a2311",archive_sha:"fad404e0b70a2311bd7a20ee741130e2ff2b125842a8eff270e0bdc01ded7f45",exe_sha:"14810c278be725ab78b33d5b8d440404a5cdfd3e5913c66fe2891db8bf13120a",version:"2016-hexium-v3",display:"Hexium 2016 Client"},
_ => Profile{year:year.into(),dir:"HexiumPlayer",archive:"HexiumPlayer.zip",exe:"HexiumPlayer.exe",url:"https://hexium.wtf/downloads/HexiumPlayer-v13.zip?v=28447d7b7922e4ca",archive_sha:"28447d7b7922e4ca884702d754d5ae6a33325cbda130ed8ea1f356b6ec50d20f",exe_sha:"8bf6ce33c3571d4e1f0bbe3e7c2d1195f31b31a5bb9da73c69b389f02626737b",version:"2020L-hexium-projectx-v14",display:"Hexium 2020 Client"} } }
pub fn root() -> Result<PathBuf> { let p=std::env::var("LOCALAPPDATA").map(PathBuf::from).context("LOCALAPPDATA is unavailable")?.join("Hexium"); fs::create_dir_all(&p)?; Ok(p) }
pub fn sha256(path: &Path) -> Result<String> { let mut f=File::open(path)?; let mut h=Sha256::new(); let mut b=[0u8;65536]; loop {let n=f.read(&mut b)?; if n==0{break} h.update(&b[..n]);} Ok(format!("{:x}",h.finalize())) }
pub fn install(p: &Profile, status: &mut impl FnMut(String)) -> Result<PathBuf> {
 let root=root()?; let dir=root.join(p.dir); let exe=dir.join(p.exe);
 if exe.exists() && sha256(&exe)?.eq_ignore_ascii_case(p.exe_sha) { status(format!("{} is already installed",p.display)); write_settings(&dir,&p.year)?; return Ok(exe); }
 status(format!("Downloading {}...",p.display)); let http=Client::builder().user_agent("HexiumLauncher/0.1.0").timeout(Duration::from_secs(300)).build()?;
 let response=http.get(p.url).send()?.error_for_status()?; let bytes=response.bytes()?;
 let mut hasher=Sha256::new(); hasher.update(&bytes); let got=format!("{:x}",hasher.finalize());
 if !got.eq_ignore_ascii_case(p.archive_sha) { bail!("Client archive SHA-256 mismatch. Expected {}, received {}",p.archive_sha,got); }
 let archive_path=root.join(p.archive); let mut f=File::create(&archive_path)?; f.write_all(&bytes)?; f.sync_all()?;
 status("Verifying and extracting client...".into()); if dir.exists(){fs::remove_dir_all(&dir)?;} fs::create_dir_all(&dir)?;
 let mut archive=ZipArchive::new(File::open(&archive_path)?)?;
 for i in 0..archive.len(){ let mut item=archive.by_index(i)?; let Some(rel)=item.enclosed_name().map(|v|v.to_owned()) else {continue}; let out=dir.join(rel); if item.is_dir(){fs::create_dir_all(&out)?;} else {if let Some(parent)=out.parent(){fs::create_dir_all(parent)?;} let mut dst=File::create(out)?; std::io::copy(&mut item,&mut dst)?;} }
 let _=fs::remove_file(&archive_path);
 if !exe.exists(){bail!("Archive did not contain {}",p.exe)}
 let actual=sha256(&exe)?; if !actual.eq_ignore_ascii_case(p.exe_sha){bail!("Client executable SHA-256 mismatch. Expected {}, received {}",p.exe_sha,actual);}
 write_settings(&dir,&p.year)?; status(format!("{} installed successfully",p.display)); Ok(exe)
}
pub fn write_settings(dir:&Path, year:&str)->Result<()> { let base=if year=="2015"||year=="2016"{LEGACY_SITE}else{SETTINGS_SITE}; let content=format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>{base}/</BaseUrl>\r\n</Settings>\r\n"); fs::write(dir.join("AppSettings.xml"),content)?; Ok(()) }
#[derive(Deserialize)] struct PlaceStatus { status: Option<i32>, #[serde(rename="joinScriptUrl")] join_script_url: Option<String> }
pub fn join(req:&LaunchRequest, status:&mut impl FnMut(String))->Result<Child>{
 if req.place_id.is_empty()||req.ticket.is_empty(){bail!("A place ID and join ticket are required.")}
 let p=profile(&req.year); let exe=install(&p,status)?; let base=if req.year=="2015"||req.year=="2016"{LEGACY_SITE}else{SETTINGS_SITE};
 let mut url=format!("{SITE}/game/PlaceLauncher.ashx?placeid={}&ticket={}&{}=true",urlencoding::encode(&req.place_id),urlencoding::encode(&req.ticket),req.year);
 if !req.job_id.is_empty(){url.push_str(&format!("&jobId={}",urlencoding::encode(&req.job_id)));}
 status("Waiting for Hexium game server...".into()); let http=Client::builder().user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) HexiumLauncher").timeout(Duration::from_secs(12)).build()?; let mut ready=false;
 for attempt in 1..=60 { status(format!("Waiting for game server ({attempt}/60)...")); match http.get(&url).send().and_then(|r|r.error_for_status()).and_then(|r|r.json::<PlaceStatus>()){Ok(v) if v.status==Some(2)&&v.join_script_url.as_deref().is_some_and(|s|!s.is_empty())=>{ready=true;break},Ok(v) if v.status.unwrap_or(0)>=3=>bail!("Hexium PlaceLauncher returned status {}",v.status.unwrap()),Err(e)=>status(format!("Server check failed: {e}")),_=>{}} thread::sleep(Duration::from_secs(1)); }
 if !ready {bail!("Timed out waiting for the Hexium game server.")}
 write_settings(exe.parent().unwrap(),&req.year)?; let client_join=url.replacen(SITE,base,1);
 let mut cmd=Command::new(&exe); cmd.current_dir(exe.parent().unwrap()).arg("-a").arg(format!("{base}/Login/Negotiate.ashx")).arg("-j").arg(client_join).arg("-t").arg(&req.ticket);
 if req.year=="2016" { let mut args=vec!["--play".to_string()]; args.extend(cmd.get_args().map(|s|s.to_string_lossy().to_string())); cmd=Command::new(&exe); cmd.current_dir(exe.parent().unwrap()).args(args); }
 status(format!("Starting {}...",p.display)); let child=cmd.spawn().map_err(|e|anyhow!("Could not start Hexium client: {e}"))?; Ok(child)
}
