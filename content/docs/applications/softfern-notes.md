---
title: Softfern Notes
description: A private, offline-first desktop notes application with sticky notes, folders, tags and a Markdown editor.
order: 2
---

Softfern Notes is a lightweight notes application for Windows, Linux and macOS. It is a calm alternative to sticky-note and plain-text editors: there are no accounts, telemetry, cloud or subscriptions, and your notes are stored in a local SQLite database.

[Download Softfern Notes](/downloads?app=softfern-notes) · [Source code](https://github.com/Softfern/Softfern-Notes) · [Release history](/releases?app=softfern-notes)

## Features

- A three-pane interface: a collapsible sidebar, the notes list and the editor.
- Create, rename, duplicate, pin, archive and delete notes. Deleted notes go to a recoverable trash.
- Automatic, debounced saving.
- Full-text search across titles and bodies, with sorting and list or grid views.
- Folders and coloured tags with per-folder note counts.
- Sticky note windows that remember their position and size, can stay on top, and have configurable opacity.
- A Markdown editor with a native preview for headings, lists, checklists, code, quotes, links and dividers.
- Undo and redo, find and replace, configurable fonts, and word and character counts.
- Import and export of `.txt`, `.md` and `.json` files, plus verified local backups.
- Customisable keyboard shortcuts and an optional system tray icon.

## Installation

| Platform | Packages |
|---|---|
| Windows 10/11 (x86_64) | `softfern-notes-windows-x86_64-setup.exe` (per-user installer), `softfern-notes-windows-x86_64-portable.zip`, `softfern-notes-windows-x86_64.exe` (standalone) |
| Linux (x86_64) | `softfern-notes-linux-x86_64.AppImage`, `softfern-notes-linux-x86_64.tar.gz` |
| macOS 12+ (Apple silicon) | `softfern-notes-macos-aarch64.app.zip` |
| macOS 12+ (Intel) | `softfern-notes-macos-x86_64.app.zip` |

Each platform has a matching `.sha256` checksum file. The portable Windows build uses the same data directory as the installed version, so it is not a separate profile. See [Installation](/docs/getting-started/installation) for verification steps and first-launch notes.

### Linux requirements

Softfern Notes needs GTK 3 and an X11 or Wayland session. The tray icon additionally needs a status notifier host; without one, the application runs normally and the tray icon is skipped.

## Your data

All notes, settings, logs and backups are stored in the `softfern-notes` folder in your [application data directory](/docs/applications/configuration#data-locations):

| File | Contents |
|---|---|
| `softfern-notes.db` | Your notes, folders and tags (SQLite) |
| `config.json` | Settings |
| `backups/` | Local backups |
| `logs/softfern-notes.log` | Diagnostic log |

Backups never leave your computer unless you copy them yourself.

## Updates

Softfern Notes never checks for updates by itself. In **Settings → About** you can run an update check against the repository URL configured there; clearing that URL disables update checks and issue links completely. You can always find the latest version on the [Downloads](/downloads?app=softfern-notes) page.

## Known limitations

- Keyboard shortcuts work while a Softfern Notes window has focus. System-wide shortcuts are not registered.
- Sticky-window opacity is supported on Windows and macOS. Linux compositors vary, so opacity is disabled there.
- Tray click handling on macOS is experimental.
- The interface is currently available in English only.
