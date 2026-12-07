---
title: Installation
description: Download a Softfern application for Windows, Linux or macOS and verify the download.
order: 2
---

Softfern applications are distributed as official [GitHub Releases](https://github.com/Softfern). The [Downloads](/downloads) page lists the latest files for each application and links directly to those release assets.

## Choose a package

Each release provides packages for the platforms the application supports. File names follow the pattern `<application>-<os>-<architecture>` followed by the package type.

| Platform | Package types |
|---|---|
| Windows (x86_64) | Per-user installer (`-setup.exe`), portable ZIP, and standalone executable (`.exe`) |
| Linux (x86_64) | AppImage and `.tar.gz` archive |
| macOS (Apple silicon and Intel) | Zipped app bundle for `aarch64` (Apple silicon) or `x86_64` (Intel) |

The exact files differ per application and release; Softfern Tasks, for example, currently ships plain ZIP and `.tar.gz` archives only. The application pages for [Softfern Notes](/apps/softfern-notes#installation), [Softfern Calc](/apps/softfern-calc#installation) and [Softfern Tasks](/apps/softfern-tasks#installation) describe each package.

## Verify the download

Every release publishes SHA-256 checksums next to the packages. Check a file before you open it, and do not install it if the checksum does not match.

On Linux and macOS, from the folder containing the download and its checksum file:

```bash
# Softfern Notes publishes one checksum file per platform
shasum -a 256 -c softfern-notes-linux-x86_64.sha256

# Or compute the hash and compare it with the published value
sha256sum softfern-calc-linux-x86_64.tar.gz
```

On Windows, in PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 .\softfern-calc-windows-x86_64-setup.exe
```

The Downloads page also shows the SHA-256 checksum of each file when one is published.

## Platform notes

### Windows

The installers are per-user and do not need administrator access. The builds are not code-signed, so Windows SmartScreen may show a warning. Choose **More info** and then **Run anyway** only after verifying the checksum.

### Linux

Make the AppImage executable before running it:

```bash
chmod +x softfern-notes-linux-x86_64.AppImage
./softfern-notes-linux-x86_64.AppImage
```

If FUSE is not available on your system, run it with `--appimage-extract-and-run`. Softfern Notes requires GTK 3 on the host.

### macOS

Extract the ZIP and move the app to `/Applications`. The macOS builds are not notarised by Apple, so Gatekeeper may block the first launch. Right-click the app and choose **Open**, or remove the quarantine attribute:

```bash
xattr -dr com.apple.quarantine "/Applications/Softfern Notes.app"
```

## Build from source

All applications can be built with a stable Rust toolchain. See [Building from source](/docs/development/building-from-source).
