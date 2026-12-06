use anyhow::{bail, Result};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command, time::Duration};

const URL: &str = "https://hexium.wtf/downloads/HexiumVoice.exe?v=8bead9a4a7224d93";
const SHA256: &str = "8bead9a4a7224d937c4cb6254d436e36e5044fda115423892778bd70fe7f54df";

pub fn start(root: &Path, ticket: &str, client_pid: u32) -> Result<()> {
    if ticket.trim().is_empty() { return Ok(()); }
    let path = root.join("HexiumVoice.exe");
    let valid = path.is_file() && hash(&path).map(|v| v.eq_ignore_ascii_case(SHA256)).unwrap_or(false);
    if !valid {
        let client = crate::config::http_client(Duration::from_secs(45),&format!("HexiumLauncher/{}",crate::config::LAUNCHER_VERSION))?;
        let bytes = client.get(URL).send()?.error_for_status()?.bytes()?;
        let got = hex::encode(Sha256::digest(&bytes));
        if !got.eq_ignore_ascii_case(SHA256) { bail!("Voice helper failed SHA-256 verification."); }
        let incoming = root.join("HexiumVoice.exe.incoming");
        fs::write(&incoming, &bytes)?;
        if !hash(&incoming)?.eq_ignore_ascii_case(SHA256) { let _ = fs::remove_file(&incoming); bail!("Voice helper staging file failed verification."); }
        fs::rename(&incoming, &path)?;
    }
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill").args(["/IM", "HexiumVoice.exe", "/T", "/F"]).creation_flags(0x08000000).status();
    }
    let mut command = Command::new(&path);
    command.arg("--ticket").arg(ticket).arg("--base-url").arg("https://hexium.wtf")
        .arg("--watch-pid").arg(client_pid.to_string()).current_dir(root);
    #[cfg(windows)] { use std::os::windows::process::CommandExt; command.creation_flags(0x08000000); }
    command.spawn()?;
    Ok(())
}

fn hash(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    Ok(hex::encode(Sha256::digest(bytes)))
}
