# Hexium Launcher (Rust)

A lightweight, open-source Windows launcher for the **Hexium Roblox revival**. This is a bootstrapper for the Hexium game client; it is not a Roblox application, game browser, avatar editor, or game engine.

## What this launcher does

- Accepts `hexium://` and legacy `bbclient://` launch links.
- Installs the Hexium 2020, 2021, 2018 and 2016 clients using the original Hexium download URLs.
- Uses the original archive and executable SHA-256 values before accepting a client install.
- Writes the appropriate `AppSettings.xml` BaseUrl.
- Waits for the Hexium `PlaceLauncher.ashx` endpoint to report that the game server is ready.
- Starts the correct client with the original negotiate, join and ticket arguments.
- Stores client files under `%LOCALAPPDATA%\Hexium`.

The 2015 URI selection currently follows the original launcher's legacy URL behavior while using the default client profile, matching the original source's profile selection logic.

## Build

Install the stable Rust toolchain, then run from Windows:

```powershell
cargo build --release
```

The executable is `target\release\hexium-launcher.exe`.

For a self-contained native Windows build, Rust does not require a separate .NET runtime. Build on Windows using the MSVC Rust target.

## URI formats

Query form:

```text
hexium://?placeId=123&ticket=JOIN_TICKET&year=2020&jobId=SERVER_ID
```

Legacy positional form:

```text
bbclient://123+JOIN_TICKET+2020+SERVER_ID
```

## Porting status

This is an active Rust rewrite, not yet a feature-complete replacement for the C# launcher. The client profile/install/verification/join path and a native Rust UI are present. Remaining parity work includes Windows protocol registration/unregistration, launcher self-update and safe handoff, original policy/cache repair routines, voice helper lifecycle, Discord IPC Rich Presence, FPS memory patching, ClientKeyResign, and hardened process creation. Those components must be ported and tested before calling this a full replacement.

## Security

Client archives and executables are checked against the SHA-256 values embedded in the original launcher source. TLS uses `reqwest` with Rustls and the platform's standard WebPKI roots. The bundled legacy CA file is retained in `assets/cacert.pem` as a source asset, but custom-root validation has not yet been wired into the HTTP client.

## License

See [LICENSE](LICENSE).
