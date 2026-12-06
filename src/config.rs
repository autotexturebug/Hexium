use anyhow::{Context, Result};
use std::{path::PathBuf,time::Duration};

pub const SITE: &str = "https://hexium.wtf";
pub const LAUNCHER_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const LEGACY_SITE: &str = "http://www.hexium.wtf";

pub fn data_dir() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local).join("Hexium"))
}

pub fn roblox_local_storage() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local).join("Roblox").join("LocalStorage").join("appStorage.json"))
}


pub fn http_client(timeout:Duration,user_agent:&str)->Result<reqwest::blocking::Client>{
    let mut builder=reqwest::blocking::Client::builder().user_agent(user_agent).timeout(timeout);
    if let Ok(certificates)=reqwest::Certificate::from_pem_bundle(include_bytes!("../assets/cacert.pem")){
        for certificate in certificates{builder=builder.add_root_certificate(certificate);}
    }
    Ok(builder.build()?)
}
