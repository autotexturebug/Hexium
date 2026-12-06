# Hexium Launcher (Rust port)

This repository is a Rust reimplementation of the core Windows launcher flow from the supplied C# source.

## Current implementation

- Parses `hexium://` and legacy `bbclient://` links.
- Registers both URI schemes under the current Windows user.
- Supports the 2020, 2021, 2018 and 2016 client profiles using the URLs and SHA-256 values from the supplied source.
- Downloads the client archive, verifies its SHA-256, extracts it with path traversal protection, then verifies the executable hash.
- Writes and verifies `AppSettings.xml`.
- Resolves place year using the Hexium API when the link does not specify a year.
- Polls `PlaceLauncher.ashx` until the server reports status 2 and a non-empty `joinScriptUrl`.
- Starts the selected client with the corresponding authentication and join arguments.
- Writes `launcher.log` in `%LOCALAPPDATA%\Hexium`.

## Not yet ported

This is a first Rust port of the core join/install path, **not feature parity with the C# launcher yet**. The following source features still need dedicated Rust implementations and testing:

- Launcher self-update via `launcher-manifest.json`.
- Discord Rich Presence named-pipe IPC.
- FPS memory patching.
- `ClientKeyResign` behavior.
- Voice helper download/startup.
- Legacy policy/cache repair and migration logic.
- The original WinForms progress UI and cancellation controls.
- The original hardened `CreateProcessW` mitigation setup.

The original C# source should remain the behavioral reference for those components. This port deliberately does not claim those features are implemented.

## Requirements

- Windows 10 or Windows 11
- Rust stable toolchain (`rustup` / `cargo`)
- Internet access to the Hexium endpoints

## Build

```powershell
cargo test
cargo build --release
```

The executable will be at `target\release\hexium-launcher.exe`.

## Registering the URI handlers

Run the launcher once. It registers `hexium://` and `bbclient://` for the current Windows user. No administrator rights are requested.

## Security notes

The client archives and executable are checked against the SHA-256 values embedded from the supplied C# project. HTTPS uses Rustls through Reqwest. Do not disable certificate verification. Review and update the pinned hashes whenever the official client packages change.

## License

See `LICENSE`.
