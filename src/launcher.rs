use anyhow::{anyhow, bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};
use url::form_urlencoded;
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

use crate::protocol::JoinRequest;

const VERSION: &str = "2.1.70";
const SITE: &str = "https://hexium.wtf";

#[derive(Clone)]
pub struct ClientProfile {
    pub folder: &'static str,
    pub archive: &'static str,
    pub exe: &'static str,
    pub url: &'static str,
    pub archive_sha: &'static str,
    pub exe_sha: &'static str,
    pub version: &'static str,
    pub display: &'static str,
}

pub fn profile(year: &str) -> ClientProfile {
    match year {
        "2021" => ClientProfile {
            pub folder: "HexiumPlayer2021", archive: "HexiumPlayer2021.zip",
            pub exe: "HexiumPlayer2021.exe",
            pub url: "https://hexium.wtf/downloads/HexiumPlayer2021-v17.zip?v=a0ad514093b17adb",
            pub archive_sha: "a0ad514093b17adb398c71be460443e5044aa4cda50629a090a702b1f8a0dda3",
            pub exe_sha: "e90338fcedc11f9d8faea5e616672e94b371fd068d3e43f65fc1a683c21c0d0c",
            pub version: "2021M-hexium-v18", display: "Hexium 2021 Client",
        },
        "2018" => ClientProfile {
            pub folder: "HexiumPlayer2018", archive: "HexiumPlayer2018.zip",
            pub exe: "HexiumPlayer2018.exe",
            pub url: "https://hexium.wtf/downloads/HexiumPlayer2018.zip?v=e435d67f65afef58",
            pub archive_sha: "e435d67f65afef58d091419016f14a7697e802ebab2b8c1b260068f2b3801d2b",
            pub exe_sha: "1cef2ee8109d0bcf7316e872e430db923ba7d84ce20351e6aece8dde5fdd1325",
            pub version: "2018-hexium-v2", display: "Hexium 2018 Client",
        },
        "2016" | "2015" => ClientProfile {
            pub folder: "HexiumPlayer2016", archive: "HexiumPlayer2016.zip",
            pub exe: "HexiumPlayer2016.exe",
            pub url: "https://hexium.wtf/downloads/HexiumPlayer2016-v2.zip?v=fad404e0b70a2311",
            pub archive_sha: "fad404e0b70a2311bd7a20ee741130e2ff2b125842a8eff270e0bdc01ded7f45",
            pub exe_sha: "14810c278be725ab78b33d5b8d440404a5cdfd3e5913c66fe2891db8bf13120a",
            pub version: "2016-hexium-v3", display: "Hexium 2016 Client",
        },
        _ => ClientProfile {
            pub folder: "HexiumPlayer", archive: "HexiumPlayer.zip", exe: "HexiumPlayer.exe",
            pub url: "https://hexium.wtf/downloads/HexiumPlayer-v13.zip?v=28447d7b7922e4ca",
            pub archive_sha: "28447d7b7922e4ca884702d754d5ae6a33325cbda130ed8ea1f356b6ec50d20f",
            pub exe_sha: "8bf6ce33c3571d4e1f0bbe3e7c2d1195f31b31a5bb9da73c69b389f02626737b",
            pub version: "2020L-hexium-projectx-v14", display: "Hexium 2020 Client",
        },
    }
}

#[derive(Deserialize)]
struct PlaceYear { year: Option<i32> }

#[derive(Deserialize)]
struct PlaceStatus {
    status: Option<i32>,
    #[serde(rename = "joinScriptUrl")]
    join_script_url: Option<String>,
}

pub fn write_log(root: &Path, message: &str) {
    let stamp = chrono_free_timestamp();
    let line = format!("[{stamp}] {message}\r\n");
    let _ = fs::OpenOptions::new().create(true).append(true)
        .open(root.join("launcher.log")).and_then(|mut f| f.write_all(line.as_bytes()));
}

fn chrono_free_timestamp() -> String {
    // UTC timestamp without an additional runtime dependency.
    format!("{:?}", std::time::SystemTime::now())
}

pub fn register_protocols(root: &Path) -> Result<()> {
    let exe = std::env::current_exe().context("Cannot determine launcher executable path")?;
    let command = format!("\"{}\" \"%1\"", exe.display());
    let classes = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags("Software\\Classes", winreg::enums::KEY_WRITE)
        .or_else(|_| RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Classes").map(|x| x.0))?;
    for scheme in ["hexium", "bbclient"] {
        let (key, _) = classes.create_subkey(format!("{scheme}\\shell\\open\\command"))?;
        key.set_value("", &command)?;
        let (root_key, _) = classes.create_subkey(scheme)?;
        root_key.set_value("URL Protocol", &"")?;
    }
    let _ = root;
    Ok(())
}

fn client_paths(root: &Path, p: &ClientProfile) -> (PathBuf, PathBuf) {
    (root.join(p.folder), root.join(p.folder).join(p.exe))
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 { break; }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn client_is_valid(root: &Path, p: &ClientProfile) -> bool {
    let (_, exe) = client_paths(root, p);
    exe.is_file() && sha256(&exe).map(|h| h.eq_ignore_ascii_case(p.exe_sha)).unwrap_or(false)
}

fn http() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(format!("HexiumLauncher/{VERSION}"))
        .timeout(Duration::from_secs(45))
        .build()?)
}

pub fn install_client(root: &Path, p: &ClientProfile) -> Result<PathBuf> {
    let (dir, exe) = client_paths(root, p);
    if client_is_valid(root, p) { return Ok(exe); }

    write_log(root, &format!("Downloading {}", p.display));
    let response = http()?.get(p.url).send()?.error_for_status()?;
    let bytes = response.bytes()?;
    let got = hex::encode(Sha256::digest(&bytes));
    if !got.eq_ignore_ascii_case(p.archive_sha) {
        bail!("Client archive SHA-256 mismatch. Expected {}, received {}.", p.archive_sha, got);
    }

    let archive_path = root.join(p.archive);
    fs::write(&archive_path, &bytes)?;
    if dir.exists() { fs::remove_dir_all(&dir)?; }
    fs::create_dir_all(root)?;

    let archive_file = File::open(&archive_path)?;
    let mut archive = zip::ZipArchive::new(archive_file)?;
    // Extract only entries whose resolved paths remain inside the installation root.
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let Some(relative) = entry.enclosed_name().map(Path::to_path_buf) else {
            bail!("Archive contains an unsafe path.");
        };
        let output = root.join(relative);
        if entry.is_dir() {
            fs::create_dir_all(&output)?;
        } else {
            if let Some(parent) = output.parent() { fs::create_dir_all(parent)?; }
            let mut out = File::create(&output)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }
    let _ = fs::remove_file(&archive_path);

    if !exe.is_file() { bail!("Archive did not contain {}", p.exe); }
    let got_exe = sha256(&exe)?;
    if !got_exe.eq_ignore_ascii_case(p.exe_sha) {
        bail!("Installed executable SHA-256 mismatch. Expected {}, received {}.", p.exe_sha, got_exe);
    }
    Ok(exe)
}

fn write_app_settings(dir: &Path, year: &str) -> Result<()> {
    let base = if year == "2016" || year == "2015" {
        "http://www.hexium.wtf"
    } else { "https://www.hexium.wtf" };
    let contents = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>{base}/</BaseUrl>\r\n</Settings>\r\n"
    );
    fs::write(dir.join("AppSettings.xml"), &contents)?;
    if fs::read_to_string(dir.join("AppSettings.xml"))? != contents {
        bail!("AppSettings.xml verification failed.");
    }
    Ok(())
}

fn determine_year(place_id: &str) -> String {
    let Ok(pid) = place_id.parse::<u64>() else { return "2020".into(); };
    let result = http().and_then(|c| c.get(format!("{SITE}/api/place-year?placeId={pid}")).send()?.error_for_status()?.json::<PlaceYear>().map_err(Into::into));
    match result.ok().and_then(|r| r.year) {
        Some(y @ (2021 | 2018 | 2016)) => y.to_string(),
        _ => "2020".into(),
    }
}

fn wait_for_server(join_url: &str, root: &Path) -> Result<()> {
    let client = http()?;
    for attempt in 1..=60 {
        write_log(root, &format!("Waiting for game server, attempt {attempt}/60"));
        match client.get(join_url).send().and_then(|r| r.error_for_status()).and_then(|r| r.json::<PlaceStatus>()) {
            Ok(status) if status.status == Some(2) && status.join_script_url.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) => {
                write_log(root, "PlaceLauncher reports server ready");
                return Ok(());
            }
            Ok(status) if status.status.unwrap_or(-1) >= 3 => bail!("PlaceLauncher returned error status {}", status.status.unwrap()),
            Ok(_) => {}
            Err(e) => write_log(root, &format!("Server poll {attempt} failed: {e}")),
        }
        thread::sleep(Duration::from_secs(1));
    }
    bail!("Timed out waiting for the Hexium game server.");
}

pub fn launch(root: &Path, mut request: JoinRequest) -> Result<()> {
    if request.year.is_empty() || request.year == "2020" {
        request.year = determine_year(&request.place_id);
    }
    let p = profile(&request.year);
    let exe = install_client(root, &p)?;
    let (dir, _) = client_paths(root, &p);
    write_app_settings(&dir, &request.year)?;

    let mut query = form_urlencoded::Serializer::new(String::new());
    query.append_pair("placeid", &request.place_id);
    query.append_pair("ticket", &request.ticket);
    query.append_pair(&format!("{}=true", request.year), "");
    if !request.job_id.is_empty() { query.append_pair("jobId", &request.job_id); }
    let mut join_url = format!("{SITE}/game/PlaceLauncher.ashx?placeid={}&ticket={}&{}=true",
        pub url::form_urlencoded::byte_serialize(request.place_id.as_bytes()).collect::<String>(),
        pub url::form_urlencoded::byte_serialize(request.ticket.as_bytes()).collect::<String>(),
        request.year);
    if !request.job_id.is_empty() {
        join_url.push_str("&jobId=");
        join_url.push_str(&url::form_urlencoded::byte_serialize(request.job_id.as_bytes()).collect::<String>());
    }
    let _ = query;
    write_log(root, &format!("Connecting to place {} using {} client", request.place_id, request.year));
    wait_for_server(&join_url, root)?;

    let client_site = if request.year == "2016" || request.year == "2015" {
        "http://www.hexium.wtf"
    } else { "https://www.hexium.wtf" };
    let client_join = join_url.replacen(SITE, client_site, 1);
    let mut args = vec![
        "-a".to_string(), format!("{client_site}/Login/Negotiate.ashx"),
        "-j".to_string(), client_join,
        "-t".to_string(), request.ticket.clone(),
    ];
    if request.year == "2016" { args.insert(0, "--play".into()); }

    write_log(root, &format!("Starting {} at {}", p.display, exe.display()));
    let mut child = Command::new(&exe)
        .args(&args)
        .current_dir(&dir)
        .stdin(Stdio::null())
        .spawn()
        .with_context(|| format!("Could not start {}", exe.display()))?;
    write_log(root, &format!("Client process started (pid {})", child.id()));
    let status = child.wait()?;
    write_log(root, &format!("Client exited: {status}"));
    Ok(())
}

pub fn install_version(root: &Path, year: &str) -> Result<PathBuf> {
    let selected = if year == "2015" { "2016" } else { year };
    let p = profile(selected);
    install_client(root, &p)
}
