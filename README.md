# Hexium Launcher (Rust)

A native Rust **launcher** for Hexium revival clients. This project is not a Roblox client or a replacement game engine: it installs the existing Hexium client and starts it when a `hexium://` or legacy `bbclient://` join link is opened.

## Current implementation

- Windows 10/11 target and `%LOCALAPPDATA%\\Hexium` data directory
- Registers `hexium://` and `bbclient://` for the current Windows user
- Parses query-style and legacy positional join links
- Selects the 2020, 2021, 2018, or 2016 client profile (2020 is the fallback)
- Downloads client ZIPs over HTTPS and checks their SHA-256 before extraction
- Rejects ZIP entries with unsafe paths
- Verifies the installed client executable SHA-256
- Writes the client `AppSettings.xml`, polls `PlaceLauncher.ashx`, and starts the client
- Writes a launcher log to `%LOCALAPPDATA%\\Hexium\\launcher.log`

The original icon, logo, certificate bundle, and license are retained in `assets/`.

## Build (Windows)

Install the stable Rust toolchain from <https://rustup.rs/>. Then, from this folder:

```powershell
cargo build --release
```

The executable will be at `target\\release\\hexium-launcher.exe`.

To run it:

```powershell
.\\target\\release\\hexium-launcher.exe
```

To test a join link, pass it as the first argument:

```powershell
.\\target\\release\\hexium-launcher.exe "hexium://join?placeId=123&ticket=YOUR_TICKET"
```

Do not commit real join tickets or session credentials.

## Repository notes

This is the clean Rust project baseline. Features from the legacy C# launcher that are not listed under **Current implementation** (including Discord Rich Presence, FPS unlocker, voice helper management, client-key resigning, launcher self-update, and process-hardening behavior) have **not yet been ported**. They should be implemented and tested as separate Rust modules before being advertised as supported. No C# or .NET runtime is required by this project.

## License

See [`assets/LICENSE`](assets/LICENSE).
