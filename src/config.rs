use anyhow::{Context, Result};
use std::path::PathBuf;

pub const SITE: &str = "https://hexium.wtf";
pub const LAUNCHER_VERSION: &str = "2.1.70";

pub fn data_dir() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local).join("Hexium"))
}
