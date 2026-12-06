use std::path::PathBuf;
use anyhow::{Context, Result};

/// Returns the per-user Hexium data directory.
pub fn data_dir() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .context("LOCALAPPDATA is not defined; Hexium Launcher requires Windows")?;
    Ok(local.join("Hexium"))
}
