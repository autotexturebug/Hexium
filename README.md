# Hexium Launcher

A Windows launcher for Hexium Roblox revival clients. It installs the selected client package, registers the `hexium://` and legacy `bbclient://` links, waits for the revival server, and starts the installed client. It is not a Roblox client implementation.

## Included

- Native Rust desktop interface with the red Phoenix Hexium branding.
- `hexium://` and `bbclient://` URI parsing and per-user Windows protocol registration.
- Client profiles for 2021, 2020, 2018, and 2016. The 2015 selection uses the legacy 2016 package, matching the original launcher behavior.
- Dev Client Mode lookup and the original 2020 development client package.
- Client archive and executable SHA-256 verification, safe ZIP extraction, and `AppSettings.xml` verification.
- Place-year lookup, server readiness polling, job ID support, and client launch arguments.
- Launcher self-update with manifest validation, download size checks, SHA-256 verification, process handoff, replacement, and restart.
- First-run configuration, last-launch record, launcher logs, old-update cleanup, Start Menu shortcut, and Windows uninstall registration.
- Legacy Roblox policy storage preparation with a backup, a one-time HTTP cache repair, and cross-process operation locks.
- Stale Hexium process cleanup without terminating unrelated Roblox clients.
- Optional process mitigation when creating the client process.
- 1000 FPS memory patching for supported clients, including the original retry and maintenance behavior.
- 2021 client key replacement with the Hexium public key.
- Verified Hexium voice helper installation and startup.
- Discord Rich Presence through the local Discord IPC pipe.

## Build

Install the stable Rust toolchain and the Visual Studio C++ build tools, then run from this directory:

```powershell
cargo check --all-targets
cargo test
cargo build --release
```

The release executable is created at `target\release\hexium-launcher.exe`.

The GitHub Actions workflow runs the same checks and release build on Windows for every push and pull request.

## Installation behavior

On startup, the launcher copies itself to `%LOCALAPPDATA%\Hexium\HexiumLauncher.exe`, registers the URI handlers for the current Windows user, and checks the Hexium update manifest in the background. Client packages are stored under `%LOCALAPPDATA%\Hexium`.

Logs are written to `%LOCALAPPDATA%\Hexium\launcher.log`. The uninstall entry and Start Menu shortcut are registered for the current Windows user; uninstall removes those entries and schedules the installation folder for deletion after the running launcher closes.

## Notes

- The launcher requires Windows. Registry registration, process mitigation, process memory features, and Discord IPC are Windows-specific.
- Client downloads and the update manifest are served by Hexium. If those endpoints or package hashes change, update the profile constants and verify the new hashes before release.
- FPS unlocking and key replacement are best-effort operations. The launcher logs failures and does not stop a game launch if either optional patch cannot be applied.
- The 2015 option is a compatibility alias for the 2016 package because the original project did not ship a separate 2015 archive.
