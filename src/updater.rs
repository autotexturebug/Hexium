use anyhow::{bail, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Duration};
use crate::config::{LAUNCHER_VERSION, SITE};

#[derive(Deserialize)]
struct Manifest { version: String, url: String, sha256: String, size: u64 }

pub fn check_and_download(root: &Path) -> Result<Option<std::path::PathBuf>> {
    let client = reqwest::blocking::Client::builder().user_agent(format!("HexiumLauncher/{LAUNCHER_VERSION}"))
        .timeout(Duration::from_secs(30)).build()?;
    let manifest: Manifest = client.get(format!("{SITE}/downloads/launcher-manifest.json?t={}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs()))
        .send()?.error_for_status()?.json()?;
    if manifest.version.trim().is_empty() || manifest.sha256.len() != 64 || manifest.size == 0 || manifest.size > 300 * 1024 * 1024 {
        bail!("The launcher update manifest is invalid.");
    }
    if !manifest.url.starts_with("https://hexium.wtf/") { bail!("The update URL is not an approved Hexium URL."); }
    if manifest.version == LAUNCHER_VERSION { return Ok(None); }
    fs::create_dir_all(root)?;
    let response = client.get(&manifest.url).send()?.error_for_status()?;
    let bytes = response.bytes()?;
    if bytes.len() as u64 != manifest.size { bail!("The update download size did not match its manifest."); }
    let digest = hex::encode(Sha256::digest(&bytes));
    if !digest.eq_ignore_ascii_case(&manifest.sha256) { bail!("The update failed SHA-256 verification."); }
    let path = root.join(format!("HexiumLauncher-{}.exe", manifest.version));
    fs::write(&path, &bytes).context("Could not save the verified update")?;
    Ok(Some(path))
}
