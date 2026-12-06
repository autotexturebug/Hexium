use anyhow::{Context, Result};
use serde::Deserialize;
#[derive(Debug,Deserialize)] pub struct Manifest { pub version:String, pub url:String, pub sha256:String, pub size:u64 }
pub fn check_manifest()->Result<Manifest>{
 let m=reqwest::blocking::Client::new().get("https://hexium.wtf/downloads/launcher-manifest.json").header("User-Agent","HexiumLauncher/0.1.0").send()?.error_for_status()?.json::<Manifest>().context("Invalid launcher update manifest")?;
 Ok(m)
}
