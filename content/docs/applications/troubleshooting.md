---
title: Troubleshooting
description: Solutions for common installation and runtime problems with Softfern applications.
order: 7
---

## Installation

### Windows shows a SmartScreen warning

Softfern builds are not code-signed, so SmartScreen may warn that the application is unrecognised. [Verify the checksum](/docs/getting-started/installation#verify-the-download) first, then choose **More info** and **Run anyway**.

### macOS says the app cannot be opened

The macOS builds are not notarised by Apple. Right-click the app in Finder and choose **Open**, or remove the quarantine attribute:

```bash
xattr -dr com.apple.quarantine "/Applications/Softfern Notes.app"
```

Replace the name with `Softfern Calc.app` for Softfern Calc. Make sure you downloaded the right package for your Mac: `aarch64` for Apple silicon (M-series) and `x86_64` for Intel.

### The AppImage does not start on Linux

Make the file executable with `chmod +x`, then run it from a terminal to see any error. If FUSE is not installed, run it with `--appimage-extract-and-run`. Softfern Notes also requires GTK 3.

### The checksum does not match

Download the file again; do not run it. If the checksum still differs, report it to the project through a private security advisory on GitHub.

## Running

### My settings were reset

The settings file could not be read, so the application started with defaults. The previous file is kept next to the new one with a `.corrupt-` suffix. See [Configuration](/docs/applications/configuration#recovering-from-an-invalid-file).

### There is no tray icon on Linux

Softfern Notes needs a status notifier host for the tray icon, which some desktops do not provide by default. Without one, the application runs normally and logs the reason the icon was skipped.

### Sticky notes ignore the opacity setting

Window opacity is disabled on Linux because compositor support varies. It works on Windows and macOS.

### A keyboard shortcut does nothing

Shortcuts only work while a Softfern Notes window has focus. Invalid shortcuts in the settings file are replaced with defaults, which you can review in the **Keyboard shortcuts** section of the settings.

### The update check fails

The update check in Softfern Notes needs a network connection and the repository URL in **Settings → About**. If it reports an error, you can always find the latest version on the [Downloads](/downloads) and [Releases](/releases) pages.

## Logs

The log file is in the application's [data directory](/docs/applications/configuration#data-locations): `logs/softfern-notes.log` for Softfern Notes and `softfern-calc.log` for Softfern Calc. Logs stay on your computer; check them for personal information before attaching them to a bug report.

## Reporting a bug

Open an issue in the application's GitHub repository with:

- the application version and package you installed,
- your operating system and version,
- steps to reproduce the problem, and
- relevant lines from the log file.

Report security vulnerabilities privately through the repository's security advisory feature instead of a public issue.
