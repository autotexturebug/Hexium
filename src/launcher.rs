
use anyhow::{anyhow, bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};
use url::form_urlencoded;

use crate::{
    config, fps_unlocker, key_resign, process_hardening,
    protocol::JoinRequest,
};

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
            folder: "HexiumPlayer2021",
            archive: "HexiumPlayer2021.zip",
            exe: "HexiumPlayer2021.exe",
            url: "https://hexium.wtf/downloads/HexiumPlayer2021-v17.zip?v=a0ad514093b17adb",
            archive_sha: "a0ad514093b17adb398c71be460443e5044aa4cda50629a090a702b1f8a0dda3",
            exe_sha: "e90338fcedc11f9d8faea5e616672e94b371fd068d3e43f65fc1a683c21c0d0c",
            version: "2021M-hexium-v18",
            display: "Hexium 2021 Client",
        },
        "2018" => ClientProfile {
            folder: "HexiumPlayer2018",
            archive: "HexiumPlayer2018.zip",
            exe: "HexiumPlayer2018.exe",
            url: "https://hexium.wtf/downloads/HexiumPlayer2018.zip?v=e435d67f65afef58",
            archive_sha: "e435d67f65afef58d091419016f14a7697e802ebab2b8c1b260068f2b3801d2b",
            exe_sha: "1cef2ee8109d0bcf7316e872e430db923ba7d84ce20351e6aece8dde5fdd1325",
            version: "2018-hexium-v2",
            display: "Hexium 2018 Client",
        },
        "2016" | "2015" => ClientProfile {
            folder: "HexiumPlayer2016",
            archive: "HexiumPlayer2016.zip",
            exe: "HexiumPlayer2016.exe",
            url: "https://hexium.wtf/downloads/HexiumPlayer2016-v2.zip?v=fad404e0b70a2311",
            archive_sha: "fad404e0b70a2311bd7a20ee741130e2ff2b125842a8eff270e0bdc01ded7f45",
            exe_sha: "14810c278be725ab78b33d5b8d440404a5cdfd3e5913c66fe2891db8bf13120a",
            version: "2016-hexium-v3",
            display: "Hexium 2016 Client",
        },
        _ => ClientProfile {
            folder: "HexiumPlayer",
            archive: "HexiumPlayer.zip",
            exe: "HexiumPlayer.exe",
            url: "https://hexium.wtf/downloads/HexiumPlayer-v13.zip?v=28447d7b7922e4ca",
            archive_sha: "28447d7b7922e4ca884702d754d5ae6a33325cbda130ed8ea1f356b6ec50d20f",
            exe_sha: "8bf6ce33c3571d4e1f0bbe3e7c2d1195f31b31a5bb9da73c69b389f02626737b",
            version: "2020L-hexium-projectx-v14",
            display: "Hexium 2020 Client",
        },
    }
}

fn dev_profile() -> ClientProfile {
    ClientProfile {
        folder: "DevClient2020",
        archive: "DevClient2020.zip",
        exe: "DevHexiumPlayerBeta.exe",
        url: "https://hexium.wtf/downloads/DevClient2020-v6.zip?v=d366375fdc431f4b",
        archive_sha: "d366375fdc431f4bdfd1fd60d89dbdb4d09201d1e1e5d56175cbb08f29b856e3",
        exe_sha: "dc3274c1b5ac3f6e158bf29055c6be567cb1435b659693ab200dcbcddbc35b9c",
        version: "2020L-dev-hexium-v7",
        display: "Hexium 2020 Dev Client",
    }
}

fn dev_client_enabled(root: &Path) -> bool {
    let result = http().and_then(|client| {
        Ok(client
            .get(format!("{}/api/dev-client-mode/status", config::SITE))
            .timeout(Duration::from_secs(5))
            .send()?
            .error_for_status()?
            .json::<serde_json::Value>()?)
    });

    match result
        .ok()
        .and_then(|value| value.get("enabled").and_then(serde_json::Value::as_bool))
    {
        Some(enabled) => {
            write_log(root, &format!("Dev Client Mode returned {enabled}"));
            enabled
        }
        None => {
            write_log(root, "Dev Client Mode check failed; using the standard client");
            false
        }
    }
}

fn selected_profile(year: &str, root: &Path) -> ClientProfile {
    if year != "2018" && year != "2016" && dev_client_enabled(root) {
        dev_profile()
    } else {
        profile(if year == "2015" { "2016" } else { year })
    }
}

#[derive(Deserialize)]
struct PlaceYear {
    year: Option<i32>,
}

#[derive(Deserialize)]
struct PlaceStatus {
    status: Option<i32>,
    #[serde(rename = "joinScriptUrl")]
    join_script_url: Option<String>,
}

pub fn write_log(root: &Path, message: &str) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let line = format!("[{stamp}] {message}\r\n");

    let _ = OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("launcher.log"))
        .and_then(|mut f| f.write_all(line.as_bytes()));
}

fn http() -> Result<Client> {
    config::http_client(
        Duration::from_secs(60),
        &format!("HexiumLauncher/{}", config::LAUNCHER_VERSION),
    )
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];

    loop {
        let count = file.read(&mut buffer)?;

        if count == 0 {
            break;
        }

        hasher.update(&buffer[..count]);
    }

    Ok(hex::encode(hasher.finalize()))
}

fn client_paths(root: &Path, profile: &ClientProfile) -> (PathBuf, PathBuf) {
    let dir = root.join(profile.folder);
    let exe = dir.join(profile.exe);

    (dir, exe)
}

fn client_is_valid(root: &Path, profile: &ClientProfile) -> bool {
    let (_, exe) = client_paths(root, profile);

    exe.is_file()
        && sha256(&exe)
            .map(|v| v.eq_ignore_ascii_case(profile.exe_sha))
            .unwrap_or(false)
}

pub fn install_client(root: &Path, profile: &ClientProfile) -> Result<PathBuf> {
    const MAX_DOWNLOAD_SIZE: u64 = 1024 * 1024 * 1024;
    const MAX_ATTEMPTS: u32 = 3;

    fs::create_dir_all(root)?;

    let _lock = crate::process_lock::acquire(
        "Local\\HexiumClientInstallV1",
        Duration::from_secs(600),
    )?;

    let (dir, exe) = client_paths(root, profile);

    if client_is_valid(root, profile) {
        write_log(
            root,
            &format!("{} is already installed and verified", profile.display),
        );

        return Ok(exe);
    }

    write_log(root, &format!("Downloading {}", profile.display));

    let download_client = config::http_client(
        Duration::from_secs(600),
        &format!("HexiumLauncher/{}", config::LAUNCHER_VERSION),
    )?;

    let archive_path = root.join(profile.archive);
    let staging_path = root.join(format!("{}.part", profile.archive));

    let mut downloaded = false;
    let mut last_error = String::new();

    for attempt in 1..=MAX_ATTEMPTS {
        write_log(
            root,
            &format!(
                "Download attempt {attempt}/{MAX_ATTEMPTS} for {}",
                profile.display
            ),
        );

        let result = (|| -> Result<()> {
            if staging_path.exists() {
                fs::remove_file(&staging_path)?;
            }

            let response = download_client
                .get(profile.url)
                .timeout(Duration::from_secs(600))
                .send()
                .context("Could not connect to the client download server")?
                .error_for_status()
                .context("The client download server returned an error")?;

            let expected_size = response.content_length();

            if expected_size.is_some_and(|size| size > MAX_DOWNLOAD_SIZE) {
                bail!("Client archive is larger than the allowed download size");
            }

            let mut staging = File::create(&staging_path)
                .context("Could not create temporary download file")?;

            let mut limited = response.take(MAX_DOWNLOAD_SIZE + 1);

            let downloaded_size = std::io::copy(&mut limited, &mut staging)
                .context("Connection interrupted while downloading the client")?;

            if downloaded_size > MAX_DOWNLOAD_SIZE {
                bail!("Client archive exceeded the 1 GB download limit");
            }

            if let Some(expected) = expected_size {
                if downloaded_size != expected {
                    bail!(
                        "Incomplete download: expected {expected} bytes, received {downloaded_size}"
                    );
                }
            }

            staging.flush()?;
            staging.sync_all()?;
            drop(staging);

            let archive_hash = sha256(&staging_path)?;

            if !archive_hash.eq_ignore_ascii_case(profile.archive_sha) {
                bail!(
                    "Client archive SHA-256 mismatch. Expected {}, received {}.",
                    profile.archive_sha,
                    archive_hash
                );
            }

            Ok(())
        })();

        match result {
            Ok(()) => {
                downloaded = true;
                write_log(root, "Client download completed and checksum verified");
                break;
            }
            Err(error) => {
                last_error = format!("{error:#}");

                write_log(
                    root,
                    &format!("Download attempt {attempt} failed: {last_error}"),
                );

                let _ = fs::remove_file(&staging_path);

                if attempt < MAX_ATTEMPTS {
                    write_log(root, "Retrying client download in 2 seconds");
                    thread::sleep(Duration::from_secs(2));
                }
            }
        }
    }

    if !downloaded {
        let _ = fs::remove_file(&staging_path);

        bail!(
            "Could not download {} after {} attempts. Last error: {}",
            profile.display,
            MAX_ATTEMPTS,
            last_error
        );
    }

    if archive_path.exists() {
        fs::remove_file(&archive_path)
            .context("Could not replace the previous client archive")?;
    }

    fs::rename(&staging_path, &archive_path)
        .context("Could not finalize the downloaded client archive")?;

    if dir.exists() {
        fs::remove_dir_all(&dir)
            .context("Could not remove the previous client installation")?;
    }

    let extraction_result = (|| -> Result<()> {
        let mut archive = zip::ZipArchive::new(File::open(&archive_path)?)?;

        for index in 0..archive.len() {
            let mut entry = archive.by_index(index)?;

            let relative = entry
                .enclosed_name()
                .ok_or_else(|| anyhow!("Client archive contains an unsafe path"))?
                .to_path_buf();

            let output = root.join(relative);

            if entry.is_dir() {
                fs::create_dir_all(&output)?;
            } else {
                if let Some(parent) = output.parent() {
                    fs::create_dir_all(parent)?;
                }

                let mut destination = File::create(&output)?;
                std::io::copy(&mut entry, &mut destination)?;
            }
        }

        if !exe.is_file() {
            bail!("Archive did not contain {}", profile.exe);
        }

        let executable_hash = sha256(&exe)?;

        if !executable_hash.eq_ignore_ascii_case(profile.exe_sha) {
            bail!(
                "Installed executable SHA-256 mismatch. Expected {}, received {}.",
                profile.exe_sha,
                executable_hash
            );
        }

        Ok(())
    })();

    let _ = fs::remove_file(&archive_path);

    if let Err(error) = extraction_result {
        write_log(
            root,
            &format!("Client extraction or verification failed: {error:#}"),
        );

        return Err(error);
    }

    write_log(
        root,
        &format!("{} installed and verified", profile.display),
    );

    Ok(exe)
}

pub fn install_version(root: &Path, year: &str) -> Result<PathBuf> {
    let profile = selected_profile(year, root);
    let exe = install_client(root, &profile)?;

    if let Some(dir) = exe.parent() {
        write_app_settings(dir, year)?;
    }

    write_install_config(root, &profile)?;

    Ok(exe)
}

fn write_install_config(root: &Path, profile: &ClientProfile) -> Result<()> {
    let path = root.join("launcher.cfg");
    let existing = fs::read_to_string(&path).unwrap_or_default();

    let mut preserved = Vec::new();

    for line in existing.lines() {
        let lower = line.to_ascii_lowercase();

        if lower.starts_with("installed=")
            || lower.starts_with("launcher-version=")
            || lower.starts_with("client-version=")
        {
            continue;
        }

        if !line.trim().is_empty() {
            preserved.push(line.to_owned());
        }
    }

    let mut lines = vec![
        "installed=true".to_owned(),
        format!("client-version={}", profile.version),
        format!("launcher-version={}", config::LAUNCHER_VERSION),
    ];

    lines.extend(preserved);

    fs::write(path, format!("{}\r\n", lines.join("\r\n")))?;

    Ok(())
}

fn write_app_settings(dir: &Path, year: &str) -> Result<()> {
    let base = if year == "2015" || year == "2016" {
        config::LEGACY_SITE
    } else {
        "https://www.hexium.wtf"
    };

    let expected = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<Settings>\r\n\t<ContentFolder>content</ContentFolder>\r\n\t<BaseUrl>{base}/</BaseUrl>\r\n</Settings>\r\n"
    );

    fs::write(dir.join("AppSettings.xml"), &expected)?;

    if fs::read_to_string(dir.join("AppSettings.xml"))? != expected {
        bail!("AppSettings.xml verification failed");
    }

    let override_dir = dir.join("ClientSettings");
    let override_file = override_dir.join("ClientAppSettings.json");

    if override_file.exists() {
        fs::remove_file(override_file)?;
    }

    if override_dir.is_dir() && fs::read_dir(&override_dir)?.next().is_none() {
        fs::remove_dir(override_dir)?;
    }

    Ok(())
}

fn determine_year(place_id: &str, root: &Path) -> String {
    let Ok(pid) = place_id.parse::<u64>() else {
        return "2020".into();
    };

    let result = http().and_then(|client| {
        Ok(client
            .get(format!("{}/api/place-year?placeId={pid}", config::SITE))
            .timeout(Duration::from_secs(6))
            .send()?
            .error_for_status()?
            .json::<PlaceYear>()?)
    });

    match result.ok().and_then(|value| value.year) {
        Some(year @ (2021 | 2018 | 2016)) => {
            write_log(root, &format!("Place {pid} resolved to client year {year}"));
            year.to_string()
        }
        _ => {
            write_log(root, "Place year lookup did not return a supported year; using 2020");
            "2020".into()
        }
    }
}

fn wait_for_server(join_url: &str, root: &Path) -> Result<()> {
    let client = http()?;

    for attempt in 1..=60 {
        write_log(root, &format!("Waiting for game server, attempt {attempt}/60"));

        match client
            .get(join_url)
            .timeout(Duration::from_secs(5))
            .send()
            .and_then(|response| response.error_for_status())
            .and_then(|response| response.json::<PlaceStatus>())
        {
            Ok(status)
                if status.status == Some(2)
                    && status
                        .join_script_url
                        .as_deref()
                        .map(|v| !v.trim().is_empty())
                        .unwrap_or(false) =>
            {
                return Ok(());
            }
            Ok(status) if status.status.unwrap_or(-1) >= 3 => {
                bail!(
                    "PlaceLauncher returned error status {}",
                    status.status.unwrap()
                );
            }
            Ok(_) => {}
            Err(error) => {
                write_log(root, &format!("Server poll {attempt} failed: {error}"));
            }
        }

        thread::sleep(Duration::from_secs(1));
    }

    bail!("Timed out waiting for the Hexium game server.")
}

fn write_last_launch(
    root: &Path,
    place_id: &str,
    year: &str,
    profile: &ClientProfile,
    dir: &Path,
    join_url: &str,
) {
    let settings = dir.join("AppSettings.xml");
    let hash = sha256(&settings).unwrap_or_default();

    let body = format!(
        "PlaceId={place_id}\r\nClientYear={year}\r\nClientVersion={}\r\nLauncherVersion={}\r\nAppSettingsPath={}\r\nAppSettingsSha256={hash}\r\nPlaceLauncherUrl={join_url}\r\n",
        profile.version,
        config::LAUNCHER_VERSION,
        settings.display()
    );

    let _ = fs::write(root.join("last-launch.txt"), &body);

    if let Ok(current) = std::env::current_exe() {
        if let Some(parent) = current.parent() {
            let _ = fs::write(parent.join("last-launch.txt"), &body);
        }
    }
}

fn stop_legacy_clients(root: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;

        let names = [
            "HexiumPlayer.exe",
            "HexiumPlayer2021.exe",
            "HexiumPlayer2018.exe",
            "HexiumPlayer2016.exe",
            "DevHexiumPlayerBeta.exe",
            "BubbaBlox.exe",
            "BBPlayerBeta.exe",
            "ProjectXPlayerBeta.exe",
            "RobloxPlayerBeta.exe",
        ];

        let quoted = names
            .iter()
            .map(|name| format!("'{}'", name))
            .collect::<Vec<_>>()
            .join(",");

        let script = format!(
            "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding; Get-CimInstance Win32_Process | Where-Object {{ $_.Name -in @({quoted}) }} | Select-Object ProcessId,Name,ExecutablePath | ConvertTo-Json -Compress"
        );

        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(0x08000000)
            .output()?;

        if !output.status.success() {
            bail!("Could not check for old Roblox/Hexium processes");
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let trimmed = stdout.trim();

        let data: serde_json::Value = if trimmed.is_empty() {
            serde_json::Value::Null
        } else {
            serde_json::from_str(trimmed)?
        };

        let mut processes = Vec::new();

        if let Some(items) = data.as_array() {
            processes.extend(items.iter());
        } else if data.is_object() {
            processes.push(&data);
        }

        let local = root
            .parent()
            .ok_or_else(|| anyhow!("Could not determine Local AppData"))?;

        let managed_roots = [
            root.to_path_buf(),
            local.join("Hexium2020Fix"),
            local.join("BubbaBlox"),
        ];

        for process in processes {
            let pid = process
                .get("ProcessId")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0) as u32;

            let name = process
                .get("Name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();

            let path = process
                .get("ExecutablePath")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();

            if pid == 0 || pid == std::process::id() || path.is_empty() {
                continue;
            }

            let path_lower = path.to_ascii_lowercase();

            let managed = managed_roots.iter().any(|base| {
                let base_text = base
                    .to_string_lossy()
                    .trim_end_matches(|c| c == '\\' || c == '/')
                    .to_ascii_lowercase();

                path_lower == base_text || path_lower.starts_with(&(base_text + "\\"))
            });

            if managed {
                write_log(
                    root,
                    &format!("Stopping stale client process {name} ({pid}) from {path}"),
                );

                let result = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(0x08000000)
                    .status()?;

                if !result.success() {
                    bail!(
                        "Could not close the previous {name} process. Close the old Hexium client and try again."
                    );
                }
            } else if name.eq_ignore_ascii_case("RobloxPlayerBeta.exe") {
                bail!(
                    "Another Roblox game is open and could overwrite the legacy menu policy cache. Close it before starting Hexium."
                );
            }
        }
    }

    Ok(())
}

fn prepare_policy_storage(root: &Path) -> Result<()> {
    let _lock = crate::process_lock::acquire(
        "Local\\HexiumPolicyStorageResetV3",
        Duration::from_secs(10),
    )?;

    let path = config::roblox_local_storage()?;

    const POLICY: &str = "{\"isSubjectToChinaPolicies\":false,\"arePaidRandomItemsRestricted\":false,\"isPaidItemTradingAllowed\":true,\"allowedExternalLinkReferences\":[]}";

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let marker = root.join("policy-cache-reset-v3.done");

    let mut values: BTreeMap<String, String> = BTreeMap::new();
    let mut backup_record = String::new();

    let original_hash = if path.is_file() {
        if fs::symlink_metadata(&path)?.file_type().is_symlink() {
            bail!("Roblox LocalStorage is a filesystem link; policy setup stopped");
        }

        let existing_hash = sha256(&path)?;

        let backup_dir = path
            .parent()
            .unwrap()
            .join("..")
            .join("..")
            .join("HexiumBackups")
            .join("RobloxLocalStorage");

        fs::create_dir_all(&backup_dir)?;

        let backup = backup_dir.join(format!(
            "appStorage-before-policy-reset-{}.json",
            existing_hash
        ));

        if !backup.exists() {
            fs::copy(&path, &backup)?;

            write_log(
                root,
                &format!("Backed up Roblox LocalStorage to {}", backup.display()),
            );
        }

        backup_record = backup.display().to_string();

        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&fs::read(&path)?) {
            if let Some(object) = json.as_object() {
                for (key, value) in object {
                    if let Some(text) = value.as_str() {
                        values.insert(key.clone(), text.to_owned());
                    }
                }
            }
        }

        Some(existing_hash)
    } else {
        None
    };

    if let Ok(existing) = fs::read(&path) {
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&existing) {
            let valid = json
                .as_object()
                .map(|object| {
                    object.values().all(|value| value.is_string())
                        && json
                            .get("PolicyServiceHttpResponse")
                            .and_then(serde_json::Value::as_str)
                            == Some(POLICY)
                })
                .unwrap_or(false);

            if valid {
                write_log(root, "Legacy Roblox policy storage is already prepared");

                let _ = fs::write(
                    &marker,
                    format!(
                        "LauncherVersion={}\r\nResult=AlreadySeeded\r\nOriginalPath={}\r\nBackupPath={}\r\n",
                        config::LAUNCHER_VERSION,
                        path.display(),
                        backup_record
                    ),
                );

                return Ok(());
            }
        }
    }

    values.insert("PolicyServiceHttpResponse".into(), POLICY.into());

    let temp = path.with_extension(format!(
        "json.hexium-{}.tmp",
        std::process::id()
    ));

    fs::write(&temp, serde_json::to_vec(&values)?)?;

    let check: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(&temp)?)?;

    if check.get("PolicyServiceHttpResponse").map(String::as_str) != Some(POLICY) {
        let _ = fs::remove_file(temp);
        bail!("Could not verify Roblox policy storage");
    }

    match &original_hash {
        Some(expected) if !sha256(&path)?.eq_ignore_ascii_case(expected) => {
            let _ = fs::remove_file(&temp);
            bail!(
                "Roblox LocalStorage changed while Hexium was preparing it; no policy cache was replaced"
            );
        }
        None if path.exists() => {
            let _ = fs::remove_file(&temp);
            bail!(
                "Roblox LocalStorage appeared while Hexium was preparing it; retry the launch"
            );
        }
        _ => {}
    }

    fs::rename(&temp, &path)?;

    let result = if backup_record.is_empty() {
        "CreatedAndSeeded"
    } else {
        "BackedUpAndUpdated"
    };

    let _ = fs::write(
        &marker,
        format!(
            "LauncherVersion={}\r\nResult={result}\r\nOriginalPath={}\r\nBackupPath={}\r\n",
            config::LAUNCHER_VERSION,
            path.display(),
            backup_record
        ),
    );

    write_log(root, "Prepared Roblox LocalStorage policy response");

    Ok(())
}

fn repair_http_cache(root: &Path) -> Result<()> {
    let _lock = crate::process_lock::acquire(
        "Local\\HexiumAvatarHttpCacheRepairV5",
        Duration::from_secs(10),
    )?;

    let marker = root.join("avatar-http-cache-repair-v5.done");

    if marker.exists() {
        return Ok(());
    }

    let temp = std::env::temp_dir().join("Roblox");
    let cache = temp.join("http");

    if temp.exists() && fs::symlink_metadata(&temp)?.file_type().is_symlink() {
        bail!("Roblox temp directory is a filesystem link; cache repair stopped");
    }

    if cache.exists() {
        if fs::symlink_metadata(&cache)?.file_type().is_symlink() {
            bail!("Roblox HTTP cache is a filesystem link; cache repair stopped");
        }

        fs::remove_dir_all(&cache)?;
    }

    fs::write(
        marker,
        format!("LauncherVersion={}\r\n", config::LAUNCHER_VERSION),
    )?;

    write_log(root, "Completed the one-time legacy Roblox HTTP cache repair");

    Ok(())
}

pub fn cleanup_old_updates(root: &Path) {
    let dir = root.join("Updates");

    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            let name = path
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or_default();

            if name.starts_with("HexiumLauncher-Update-")
                && (path
                    .extension()
                    .and_then(|value| value.to_str())
                    .is_some_and(|value| value.eq_ignore_ascii_case("exe"))
                    || name.ends_with(".exe.part"))
            {
                let _ = fs::remove_file(path);
            }
        }
    }
}

pub fn launch(root: &Path, mut request: JoinRequest) -> Result<()> {
    if request.year.is_empty() {
        request.year = determine_year(&request.place_id, root);
    }

    let profile = selected_profile(&request.year, root);
    let exe = install_client(root, &profile)?;

    write_install_config(root, &profile)?;

    let (dir, _) = client_paths(root, &profile);

    write_app_settings(&dir, &request.year)?;

    let client_site = if request.year == "2015" || request.year == "2016" {
        config::LEGACY_SITE
    } else {
        "https://www.hexium.wtf"
    };

    let mut query = form_urlencoded::Serializer::new(String::new());

    query.append_pair("placeid", &request.place_id);
    query.append_pair("ticket", &request.ticket);
    query.append_pair(&format!("{}", request.year), "true");

    if !request.job_id.is_empty() {
        query.append_pair("jobId", &request.job_id);
    }

    let join_url = format!(
        "{}/game/PlaceLauncher.ashx?{}",
        config::SITE,
        query.finish()
    );

    write_log(
        root,
        &format!(
            "Connecting to place {} with {} client",
            request.place_id, request.year
        ),
    );

    wait_for_server(&join_url, root)?;

    let client_join_url = join_url.replacen(config::SITE, client_site, 1);

    let mut args = vec![
        "-a".to_string(),
        format!("{client_site}/Login/Negotiate.ashx"),
        "-j".into(),
        client_join_url.clone(),
        "-t".into(),
        request.ticket.clone(),
    ];

    if request.year == "2016" {
        args.insert(0, "--play".into());
    }

    stop_legacy_clients(root)?;
    repair_http_cache(root)?;
    prepare_policy_storage(root)?;

    let safe_launch_url = format!(
        "{}/game/PlaceLauncher.ashx?placeid={}&{}=true{}",
        config::SITE,
        request.place_id,
        request.year,
        if request.job_id.is_empty() {
            String::new()
        } else {
            format!(
                "&jobId={}",
                form_urlencoded::byte_serialize(request.job_id.as_bytes())
                    .collect::<String>()
            )
        }
    );

    write_last_launch(
        root,
        &request.place_id,
        &request.year,
        &profile,
        &dir,
        &safe_launch_url,
    );

    write_log(
        root,
        &format!("Starting {} from {}", profile.display, exe.display()),
    );

    let mut child = match process_hardening::start(
        &exe,
        &args,
        &dir,
        |line| write_log(root, line),
    )? {
        Some(process) => process,
        None => {
            write_log(
                root,
                "Starting the client without the optional process mitigation policy",
            );

            process_hardening::ClientProcess::from_child(
                Command::new(&exe)
                    .args(&args)
                    .current_dir(&dir)
                    .stdin(Stdio::null())
                    .spawn()?,
            )
        }
    };

    let pid = child.id();

    write_log(root, &format!("Client process started (pid {pid})"));

    if request.year != "2018" && request.year != "2016" {
        fps_unlocker::start(pid, root.to_path_buf());
    }

    key_resign::start(pid, profile.version, root.to_path_buf());

    if let Err(error) = crate::voice::start(root, &request.ticket, pid) {
        write_log(
            root,
            &format!("Voice helper could not be started: {error:#}"),
        );
    }

    crate::discord_rpc::start(
        pid,
        &request.place_id,
        config::SITE,
        root.to_path_buf(),
    );

    let status = child.wait()?;

    write_log(root, &format!("Client exited with {status}"));

    Ok(())
}
