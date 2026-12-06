use anyhow::Result;
use std::path::{Path, PathBuf};
use crate::launcher;

pub fn install(root: &Path, year: &str) -> Result<PathBuf> {
    std::fs::create_dir_all(root)?;
    launcher::install_version(root, year)
}
