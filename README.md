# Hexium Launcher

An open-source desktop launcher and URI protocol handler for the Hexium 2020 client, developed using C# and .NET WinForms.

> **Need help?** If something in this README is unclear or you run into an issue, feel free to ask in our Discord server.

## Features

- **URI Protocol Support** – Handles `hexium://` and legacy `bbclient://` links, allowing you to join games directly through your browser.
- **Client Management** – Automatically downloads, installs, extracts, and manages the Hexium client in `%LOCALAPPDATA%\Hexium`.
- **File Integrity Checks** – Verifies SHA-256 hashes of client archives and executables before launching.
- **Automatic Updates** – Checks the launcher manifest at `/downloads/launcher-manifest.json` and downloads available updates over HTTPS.
- **FPS Unlocker** – Adjusts the client's frame rate limit to remove the default 60 FPS cap.
- **Discord Rich Presence** – Shows your current game, place information, and session duration on Discord.
- **TLS Certificate Support** – Includes an embedded `cacert.pem` certificate bundle to help maintain secure HTTPS connections across Windows versions.

## Building from Source

### Requirements

- .NET 6.0 SDK or newer
- Windows 10 or Windows 11
- Visual Studio 2022 or VS Code (optional)

### 1. Clone the Repository

```bash
git clone https://github.com/autotexturebug/Hexium/Launcher.git
cd Launcher
```

### 2. Build the Project

To compile a debug build, run:

```bash
dotnet build HexiumLauncher.csproj
```

### 3. Publish a Release Build

To create a standalone Windows executable with the .NET runtime included, run:

```bash
dotnet publish HexiumLauncher.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:EnableCompressionInSingleFile=true -o ./dist
```

Once publishing is complete, the executable will be located at:

```text
./dist/HexiumLauncher.exe
```

Users will not need to install the .NET runtime separately.

## Security Information

Hexium Launcher interacts with Windows to install and update client files, register URI protocols, and adjust the game's frame rate settings.

Because of these operations, some antivirus products and automated sandbox environments may flag certain behaviors as suspicious. These detections should be investigated individually rather than automatically assumed to be false positives.

The project is open source, so its implementation can be reviewed directly.

### Common Sandbox Detections

#### 1. Unsigned Image Loaded Into LSASS Process

**What does this mean?**

Windows uses the Security Support Provider Interface (SSPI) and Schannel for TLS connections and certificate validation. Some security monitoring rules flag unsigned applications that initiate network connections involving these Windows components.

**Why might Hexium Launcher trigger it?**

The launcher uses HTTPS to retrieve updates and communicate with its endpoints. Windows handles parts of TLS authentication through its security infrastructure, which may cause generic sandbox rules to generate alerts.

This detection alone does not establish that the application is accessing credentials or performing malicious activity.

#### 2. Sysmon File Executable Creation Detected

**What does this mean?**

Sysmon monitors executable file creation on Windows. Security rules may report an event whenever an application writes an executable to disk.

**Why might Hexium Launcher trigger it?**

The launcher downloads and extracts the Hexium client, including `HexiumPlayer.exe`, into its local installation directory.

Executable creation is expected during this process, although the origin and integrity of downloaded files should always be verified.

#### 3. Is Hexium Launcher a RAT or Keylogger?

Hexium Launcher is intended to function as a game launcher, not a remote access tool or keylogger.

The source code should be reviewed for the following behaviors:

- Keyboard hooks or input monitoring.
- Unauthorized remote command execution.
- Hidden network listeners or reverse shells.
- Credential collection or token theft.
- Unauthorized background data collection.

No security claim should replace an independent review of the actual source code.

#### 4. Windows Defender and SmartScreen Warnings

Windows may display warnings when running newly compiled or unsigned applications.

This can happen because the executable has limited reputation or lacks an Authenticode digital signature.

An unsigned application is not automatically malicious, but a SmartScreen warning should not be ignored. Only run builds from sources you trust and verify their integrity before use.

## License

Hexium Launcher is an open-source project. See the repository for licensing information and contribution guidelines.
