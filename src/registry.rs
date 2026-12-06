use anyhow::{Context, Result};
use std::path::Path;

#[cfg(windows)]
pub fn register_protocols(_root: &Path) -> Result<()> {
    use winreg::{enums::{HKEY_CURRENT_USER, KEY_WRITE}, RegKey};
    let exe = std::env::current_exe().context("Cannot determine launcher executable path")?;
    let command = format!("\"{}\" \"%1\"", exe.display());
    let classes = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes", KEY_WRITE)
        .or_else(|_| RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Classes").map(|v| v.0))?;
    for scheme in ["hexium", "bbclient"] {
        let (key, _) = classes.create_subkey(format!("{scheme}\\shell\\open\\command"))?;
        key.set_value("", &command)?;
        let (root, _) = classes.create_subkey(scheme)?;
        root.set_value("URL Protocol", &"")?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn register_protocols(_root: &Path) -> Result<()> { anyhow::bail!("Protocol registration requires Windows") }

#[cfg(windows)]
pub fn uninstall() -> Result<()> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let classes = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes", winreg::enums::KEY_WRITE)?;
    for scheme in ["hexium", "bbclient"] { let _ = classes.delete_subkey_all(scheme); }
    Ok(())
}

#[cfg(not(windows))]
pub fn uninstall() -> Result<()> { anyhow::bail!("Uninstall requires Windows") }
