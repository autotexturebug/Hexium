# Hexium Rust Fork Launcher

The Rust rewrite of the Hexium Roblox revival launcher. Built to manage Hexium client installations, handle game joining, register Windows protocols, and keep the launcher updated.

This project is a launcher for the Hexium Roblox revival, not a standalone Roblox client. It manages the supported Hexium game clients and launches them when joining a game.

## Features

- **Fully written in Rust:** Native Windows desktop application built with Rust and egui.
- **Phoenix branding:** Custom red Hexium interface and launcher identity.
- **Protocol support:** Registers `hexium://` and legacy `bbclient://` links with Windows.
- **Multiple client versions:** Supports 2021, 2020, 2018, and 2016 clients. The 2015 option uses the legacy 2016 package.
- **Development client:** Supports Hexium's Dev Client Mode for the 2020 client.
- **Automatic client installation:** Downloads, extracts, and verifies the required client files.
- **File verification:** Uses SHA-256 checks to verify downloaded archives and installed executables.
- **Game joining:** Resolves place versions, checks server availability, and handles place IDs, tickets, and job IDs.
- **Automatic updates:** Checks the Hexium update manifest and supports verified launcher updates.
- **FPS unlocker:** Includes the 1000 FPS memory patch for supported clients.
- **Key replacement:** Supports replacing the 2021 client's key with the Hexium public key.
- **Voice support:** Installs and starts the Hexium voice helper.
- **Discord Rich Presence:** Displays game activity through Discord's local IPC connection.
- **Process management:** Handles previous Hexium client processes without terminating unrelated Roblox clients.
- **Legacy compatibility:** Includes Roblox policy storage preparation and HTTP cache repair for older clients.
- **Windows integration:** Registers protocol handlers, creates Start Menu shortcuts, and adds an uninstall entry.
- **Logging:** Records launcher activity, installation results, update checks, and errors.

## Built With

- Rust
- egui / eframe
- reqwest
- serde
- SHA-256
- Windows APIs

## Building

### Requirements

- Windows
- Stable Rust toolchain
- Visual Studio C++ Build Tools

### Clone the repository

```powershell
git clone https://github.com/autotexturebug/Hexium.git
cd Hexium
```

### Build

```powershell
cargo check --all-targets
cargo test
cargo build --release
```

The compiled launcher will be located at:

```text
target\release\hexium-launcher.exe
```

## Installation

When started, the launcher installs its executable under:

```text
%LOCALAPPDATA%\Hexium\HexiumLauncher.exe
```

Client files are stored in the Hexium installation directory:

```text
%LOCALAPPDATA%\Hexium
```

The launcher also registers the supported Windows URI protocols, creates a Start Menu shortcut, and adds an uninstall entry for the current Windows user.

Launcher logs are stored at:

```text
%LOCALAPPDATA%\Hexium\launcher.log
```

## Client Downloads

Client packages and launcher updates are hosted by Hexium.

Each supported client has its own download URL and SHA-256 verification hash. When a package changes, its corresponding profile information and hashes must also be updated in the launcher source.

The launcher retries failed client downloads and verifies downloaded archives before extracting them.

## Compatibility

- Designed for Windows.
- Manages existing Hexium client packages; it does not implement Roblox's rendering engine or game client.
- The 2015 option uses the 2016 client package for compatibility.
- FPS unlocking and key replacement are optional operations.
- Some legacy client features require additional Windows-specific functionality.

## Links

- **GitHub:** https://github.com/autotexturebug/Hexium
- **Website:** https://hexium.wtf
