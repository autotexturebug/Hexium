#![cfg_attr(not(windows), allow(dead_code))]

mod launcher;
mod protocol;

use anyhow::{Context, Result};
use std::{env, path::PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Hexium Launcher: {error:#}");
        #[cfg(windows)]
        show_error(&format!("{error:#}"));
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    #[cfg(not(windows))]
    anyhow::bail!("Hexium Launcher currently targets Windows 10/11.");

    #[cfg(windows)]
    {
        let args: Vec<String> = env::args().skip(1).collect();
        let raw_uri = args.first().map(String::as_str).unwrap_or("");
        let parsed = protocol::parse_uri(raw_uri)?;
        let root = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .context("LOCALAPPDATA is not defined")?
            .join("Hexium");

        std::fs::create_dir_all(&root)?;
        launcher::write_log(&root, "Launcher started");
        launcher::register_protocols(&root)?;

        if parsed.place_id.is_empty() {
            println!("Hexium Launcher is installed. Open a hexium:// game link to join.");
            return Ok(());
        }

        launcher::launch(&root, parsed)
    }
}

#[cfg(windows)]
fn show_error(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let title: Vec<u16> = "Hexium Launcher".encode_utf16().chain(Some(0)).collect();
    let body: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    unsafe { MessageBoxW(0, body.as_ptr(), title.as_ptr(), MB_OK | MB_ICONERROR); }
}
