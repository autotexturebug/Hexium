use anyhow::{Context, Result};
use std::path::Path;

#[cfg(windows)]
pub fn register_protocols(root:&Path)->Result<()>{
    use winreg::{enums::{HKEY_CURRENT_USER,KEY_WRITE},RegKey};
    let launcher=root.join("HexiumLauncher.exe");
    if !launcher.is_file(){anyhow::bail!("Installed HexiumLauncher.exe was not found");}
    let classes=RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes",KEY_WRITE)
        .or_else(|_|RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Classes").map(|v|v.0))?;
    let command=format!("\"{}\" \"%1\"",launcher.display());
    for scheme in ["hexium","bbclient"]{
        let (key,_)=classes.create_subkey(scheme)?;
        key.set_value("",&"URL:Hexium Protocol")?;
        key.set_value("URL Protocol",&"")?;
        let (icon,_)=key.create_subkey("DefaultIcon")?;
        icon.set_value("",&format!("\"{}\",0",launcher.display()))?;
        let (cmd,_)=key.create_subkey("shell\\open\\command")?;
        cmd.set_value("",&command)?;
    }
    let uninstall=RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hexium")?.0;
    uninstall.set_value("DisplayName",&"Hexium")?;
    uninstall.set_value("DisplayIcon",&launcher.to_string_lossy().to_string())?;
    uninstall.set_value("UninstallString",&format!("\"{}\" --uninstall",launcher.display()))?;
    uninstall.set_value("InstallLocation",&root.to_string_lossy().to_string())?;
    uninstall.set_value("Publisher",&"Hexium")?;
    uninstall.set_value("DisplayVersion",&crate::config::LAUNCHER_VERSION)?;
    uninstall.set_value("NoModify",&1u32)?;
    uninstall.set_value("NoRepair",&1u32)?;
    let programs=std::env::var_os("APPDATA").context("APPDATA is not set")?;
    let shortcut=std::path::PathBuf::from(programs).join("Microsoft\\Windows\\Start Menu\\Programs\\Hexium");
    std::fs::create_dir_all(&shortcut)?;
    std::fs::write(shortcut.join("Hexium.url"),format!("[InternetShortcut]\r\nURL=hexium://\r\nIconFile={}\r\nIconIndex=0\r\n",launcher.display()))?;
    Ok(())
}
#[cfg(not(windows))]
pub fn register_protocols(_root:&Path)->Result<()>{anyhow::bail!("Protocol registration requires Windows")}

#[cfg(windows)]
pub fn unregister_protocols()->Result<()>{
    use winreg::{enums::{HKEY_CURRENT_USER,KEY_WRITE},RegKey};
    let classes=RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes",KEY_WRITE)?;
    for scheme in ["hexium","bbclient"]{let _=classes.delete_subkey_all(scheme);}
    Ok(())
}
#[cfg(not(windows))]
pub fn unregister_protocols()->Result<()>{anyhow::bail!("Protocol removal requires Windows")}

#[cfg(windows)]
pub fn uninstall(root:&Path)->Result<()>{
    use std::os::windows::process::CommandExt;
    unregister_protocols()?;
    use winreg::{enums::{HKEY_CURRENT_USER,KEY_WRITE},RegKey};
    let _=RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall",KEY_WRITE)?.delete_subkey_all("Hexium");
    if let Some(appdata)=std::env::var_os("APPDATA"){let shortcut=std::path::PathBuf::from(appdata).join("Microsoft\\Windows\\Start Menu\\Programs\\Hexium");let _=std::fs::remove_dir_all(shortcut);}
    if root.exists(){
        let escaped = root.to_string_lossy().replace('\'', "''");
        let script = format!("Start-Sleep -Seconds 3; for ($i = 0; $i -lt 300; $i++) {{ Remove-Item -LiteralPath '{escaped}' -Recurse -Force -ErrorAction SilentlyContinue; if (-not (Test-Path -LiteralPath '{escaped}')) {{ break }}; Start-Sleep -Seconds 1 }}");
        std::process::Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-Command", &script]).creation_flags(0x08000000).spawn()?;
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn uninstall(_root:&Path)->Result<()>{anyhow::bail!("Uninstall requires Windows")}

#[cfg(windows)]
pub fn verify(root:&Path)->Result<()>{
    use winreg::{enums::HKEY_CURRENT_USER,RegKey};
    let classes=RegKey::predef(HKEY_CURRENT_USER);
    let expected=format!("\"{}\" \"%1\"",root.join("HexiumLauncher.exe").display());
    for scheme in ["hexium","bbclient"]{
        let key=classes.open_subkey(format!("Software\\Classes\\{scheme}\\shell\\open\\command"))?;
        let actual:String=key.get_value("")?;
        if !actual.eq_ignore_ascii_case(&expected){anyhow::bail!("{scheme} protocol registration does not point to Hexium");}
    }
    Ok(())
}
#[cfg(not(windows))]
pub fn verify(_root:&Path)->Result<()>{anyhow::bail!("Protocol verification requires Windows")}
