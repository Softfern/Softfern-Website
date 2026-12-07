---
title: Configuration
description: Where Softfern applications store settings and data, and how settings are validated and recovered.
order: 6
---

Every setting can be changed from the application's settings screen. This page explains where the settings are stored and what happens when a settings file is invalid, which is useful for backups, moving to a new computer or troubleshooting.

## Data locations

Each application keeps everything in its own folder inside the operating system's per-user data directory:

| Platform | Data directory |
|---|---|
| Windows | `%APPDATA%\<application>` |
| Linux | `$XDG_DATA_HOME/<application>`, which defaults to `~/.local/share/<application>` |
| macOS | `~/Library/Application Support/<application>` |

`<application>` is `softfern-notes` or `softfern-calc`.

Softfern Tasks uses the platform configuration and data directories instead (for example `~/.config/softferntasks` and `~/.local/share/softferntasks` on Linux) and shows the exact paths under **Settings → Data**. Set `SOFTFERN_TASKS_HOME` to keep all of its files in one directory.

### Softfern Notes

| Path | Contents |
|---|---|
| `config.json` | Settings |
| `softfern-notes.db` | Notes, folders and tags |
| `backups/` | Local backups |
| `logs/softfern-notes.log` | Log file |

### Softfern Calc

| Path | Contents |
|---|---|
| `config.json` | Settings |
| `history.json` | Calculation history |
| `softfern-calc.log` | Log file |

## Settings files

Settings are stored as JSON and written atomically, so an interrupted save cannot leave a half-written file. Settings files are version tolerant: unknown or missing fields fall back to their defaults when an application is upgraded.

Out-of-range values are corrected when settings load. For example, Softfern Notes keeps the autosave delay between 200 milliseconds and 60 seconds, the interface scale between 0.75 and 2.0, and replaces invalid colours and keyboard shortcuts with their defaults.

### Recovering from an invalid file

If a settings file cannot be read, the application does not fail to start. It renames the damaged file with a `.corrupt-` suffix followed by a timestamp, and starts with default settings. You can open the preserved file to recover your previous values.

## Resetting settings

Softfern Notes has a **Reset settings** button in its settings. For either application you can also reset by hand: close the application and delete `config.json`. Notes and calculation history are stored in separate files and are not affected.

## Backups and moving to a new computer

Close the application and copy its data folder. To restore, copy the folder back to the same location on the new computer before starting the application.

Softfern Notes can also create verified backups automatically, at an interval you choose, and export notes as `.txt`, `.md` or `.json`.

## Network settings

Softfern Notes stores a repository URL used only for the optional update check and issue links. Clear it in **Settings → About** to disable both. Softfern Calc has no network settings because it never connects to the network.
