# Hexium Launcher

Native Windows launcher for the Hexium Roblox revival clients. The launcher installs and starts existing client builds; it is not a Roblox client implementation.

## Build

Install the stable Rust toolchain and the MSVC C++ build tools. From this directory run:

```powershell
cargo build --release
```

The executable is written to `target\release\hexium-launcher.exe`.

## Runtime files

Client files, configuration, and logs are stored in `%LOCALAPPDATA%\Hexium`.

## Supported client selection

The installer currently has verified package profiles for 2020, 2016, 2018, and 2021. The 2015 selection uses the legacy 2016 package profile because the source project did not contain a separate 2015 package manifest.

## Included behavior

- `hexium://` and `bbclient://` link parsing
- Per-client archive and executable SHA-256 checks
- Safe ZIP extraction
- Client AppSettings.xml generation and verification
- Place-year lookup and PlaceLauncher readiness polling
- Windows protocol registration
- Verified voice helper download and launch
- Launcher update manifest validation and verified update download
- Launcher UI, client install/repair, play, logging, and protocol removal

The original project also includes process-memory FPS patching, client public-key resigning, process mitigation attributes, and Discord Rich Presence. Those native integrations have not been ported in this version and are not represented as working features. The update module downloads and verifies an update but does not yet replace the running executable.
