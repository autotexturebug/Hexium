
use serde_json::{json, Value};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::PathBuf,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const CLIENT_ID: &str = "1579042159670198413";

// These must match the asset names uploaded in the Discord Developer Portal.
const LARGE_IMAGE: &str = "hexium_phoenix";
const SMALL_IMAGE: &str = "roblox";

pub fn start(pid: u32, place_id: &str, site: &str, root: PathBuf) {
    let place = place_id.to_owned();
    let site = site.to_owned();

    thread::spawn(move || {
        let game = fetch_game_name(&site, &place, &root);

        crate::launcher::write_log(
            &root,
            &format!("Discord Rich Presence game name: {game}"),
        );

        run_loop(pid, &game, &root);
    });
}

fn fetch_game_name(site: &str, place: &str, root: &std::path::Path) -> String {
    if place.trim().is_empty() {
        return "Hexium".into();
    }

    let result = (|| -> anyhow::Result<String> {
        let url = format!(
            "{}/apisite/games/v1/games/multiget-place-details?placeIds={}",
            site.trim_end_matches('/'),
            url::form_urlencoded::byte_serialize(place.as_bytes()).collect::<String>()
        );

        let response = crate::config::http_client(
            Duration::from_secs(5),
            "HexiumLauncher",
        )?
        .get(url)
        .send()?
        .error_for_status()?
        .json::<Value>()?;

        Ok(response
            .as_array()
            .and_then(|items| items.first())
            .and_then(|item| item.get("name"))
            .and_then(Value::as_str)
            .filter(|name| !name.trim().is_empty())
            .unwrap_or("Hexium")
            .to_owned())
    })();

    match result {
        Ok(name) => name,
        Err(error) => {
            crate::launcher::write_log(
                root,
                &format!("Discord RPC game lookup failed: {error:#}"),
            );
            "Hexium".into()
        }
    }
}

fn run_loop(pid: u32, game: &str, root: &std::path::Path) {
    let start = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);

    let activity = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": pid,
            "activity": {
                "details": game,
                "state": "Playing Hexium Phoenix",
                "timestamps": {
                    "start": start
                },
                "assets": {
                    "large_image": LARGE_IMAGE,
                    "large_text": "Hexium Phoenix",
                    "small_image": SMALL_IMAGE,
                    "small_text": "Roblox"
                },
                "buttons": [
                    {
                        "label": "Visit Hexium",
                        "url": "https://hexium.wtf"
                    }
                ]
            }
        },
        "nonce": format!("{start}-{pid}")
    });

    let mut logged_missing_discord = false;

    while process_alive(pid) {
        match connect_discord(root) {
            Ok(mut stream) => {
                logged_missing_discord = false;

                if let Err(error) = write_packet(&mut stream, 1, &activity) {
                    crate::launcher::write_log(
                        root,
                        &format!("Discord RPC activity update failed: {error}"),
                    );
                    thread::sleep(Duration::from_secs(5));
                    continue;
                }

                crate::launcher::write_log(
                    root,
                    "Discord Rich Presence activity sent successfully",
                );

                let mut last_refresh = Instant::now();
                let mut connected = true;

                while process_alive(pid) {
                    thread::sleep(Duration::from_secs(2));

                    if last_refresh.elapsed() >= Duration::from_secs(15) {
                        if let Err(error) = write_packet(&mut stream, 1, &activity) {
                            crate::launcher::write_log(
                                root,
                                &format!("Discord RPC connection lost: {error}"),
                            );
                            connected = false;
                            break;
                        }

                        last_refresh = Instant::now();
                    }
                }

                if !process_alive(pid) {
                    let clear = json!({
                        "cmd": "SET_ACTIVITY",
                        "args": {
                            "pid": pid,
                            "activity": null
                        },
                        "nonce": format!("clear-{pid}")
                    });

                    let _ = write_packet(&mut stream, 1, &clear);

                    crate::launcher::write_log(
                        root,
                        "Discord Rich Presence cleared",
                    );

                    break;
                }

                if !connected {
                    thread::sleep(Duration::from_secs(5));
                }
            }

            Err(error) => {
                if !logged_missing_discord {
                    crate::launcher::write_log(
                        root,
                        &format!("Discord RPC connection unavailable: {error}"),
                    );
                    logged_missing_discord = true;
                }

                thread::sleep(Duration::from_secs(5));
            }
        }
    }
}

fn connect_discord(root: &std::path::Path) -> std::io::Result<File> {
    let mut last_error = None;

    for index in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{index}");

        match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(mut stream) => {
                let handshake = json!({
                    "v": 1,
                    "client_id": CLIENT_ID
                });

                write_packet(&mut stream, 0, &handshake)?;

                let (opcode, response) = read_packet(&mut stream)?;

                if opcode == 2 {
                    return Err(std::io::Error::other(format!(
                        "Discord rejected the RPC handshake: {response}"
                    )));
                }

                if opcode != 1
                    || response.get("cmd").and_then(Value::as_str) != Some("DISPATCH")
                    || response.get("evt").and_then(Value::as_str) != Some("READY")
                {
                    return Err(std::io::Error::other(format!(
                        "Unexpected Discord handshake response: {response}"
                    )));
                }

                crate::launcher::write_log(
                    root,
                    &format!("Connected to Discord IPC pipe {index}"),
                );

                return Ok(stream);
            }

            Err(error) => {
                last_error = Some(error);
            }
        }
    }

    Err(last_error.unwrap_or_else(|| {
        std::io::Error::other("No Discord IPC pipe was available")
    }))
}

fn write_packet(
    stream: &mut File,
    opcode: u32,
    payload: &Value,
) -> std::io::Result<()> {
    let body = serde_json::to_vec(payload)
        .map_err(std::io::Error::other)?;

    stream.write_all(&opcode.to_le_bytes())?;
    stream.write_all(&(body.len() as u32).to_le_bytes())?;
    stream.write_all(&body)?;
    stream.flush()
}

fn read_packet(stream: &mut File) -> std::io::Result<(u32, Value)> {
    let mut header = [0u8; 8];
    stream.read_exact(&mut header)?;

    let opcode = u32::from_le_bytes(
        header[0..4].try_into().unwrap(),
    );

    let size = u32::from_le_bytes(
        header[4..8].try_into().unwrap(),
    ) as usize;

    if size > 1024 * 1024 {
        return Err(std::io::Error::other(
            "Discord IPC response was too large",
        ));
    }

    let mut body = vec![0; size];
    stream.read_exact(&mut body)?;

    let response = serde_json::from_slice(&body)
        .map_err(std::io::Error::other)?;

    Ok((opcode, response))
}

#[cfg(windows)]
fn process_alive(pid: u32) -> bool {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(
            access: u32,
            inherit: i32,
            process_id: u32,
        ) -> *mut c_void;

        fn WaitForSingleObject(
            handle: *mut c_void,
            milliseconds: u32,
        ) -> u32;

        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    unsafe {
        let handle = OpenProcess(0x00100000, 0, pid);

        if handle.is_null() {
            return false;
        }

        let alive = WaitForSingleObject(handle, 0) == 0x00000102;

        CloseHandle(handle);

        alive
    }
}

#[cfg(not(windows))]
fn process_alive(_pid: u32) -> bool {
    false
}
