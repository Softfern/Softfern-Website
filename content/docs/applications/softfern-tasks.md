---
title: Softfern Tasks
description: A simple, modern task manager with projects, deadlines, priorities, local storage and optional self-hosted sync.
order: 4
---

Softfern Tasks is a native desktop task manager for Windows, Linux and macOS, written in Rust with [Iced](https://iced.rs) and the Softfern design system. Your tasks are stored on your computer and everything works offline. An optional, self-hostable server keeps several devices in sync.

[Download Softfern Tasks](/downloads?app=softfern-tasks) · [Source code](https://github.com/Softfern/Softfern-Tasks) · [Release history](/releases?app=softfern-tasks)

## Features

- **Dashboard:** overdue tasks, tasks due today and upcoming tasks, with statistics, project progress and recent activity.
- **Tasks:** title, description, due date and time, priority (Low, Normal, High, Urgent), status (To do, In progress, Completed, Cancelled), project, tags and subtasks.
- **Views:** Inbox (tasks without a project), Today (including overdue tasks), Upcoming (the next seven days), All tasks, Completed, and one view per project or tag.
- **Projects** with a colour, description and progress bar. Deleting a project moves its tasks to the inbox.
- **Tags:** several per task, with filtering by one or more tags.
- **Search, filters and sorting** by status, priority, project, tags and due date.
- **Quick add:** type a title and press Enter. The new task takes the current view's project, tag or due date.
- **Export and import** everything as JSON, merging with or replacing your data.
- Light, dark and system themes, compact density, high contrast, and a layout that adapts to narrow windows.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N | New task |
| Ctrl+Shift+N | New project |
| Ctrl+F or / | Search |
| Ctrl+L | Quick add |
| Ctrl+S or Ctrl+Enter | Save the open editor |
| Ctrl+1 to Ctrl+8 | Switch views |
| Esc | Close dialogs |
| F1 | Show all shortcuts |

## Installation

| Platform | Package |
|---|---|
| Windows (x86_64) | `softfern-tasks-windows-x86_64.zip` |
| Linux (x86_64) | `softfern-tasks-linux-x86_64.tar.gz` |
| macOS 12+ (Apple silicon) | `softfern-tasks-macos-aarch64.zip` |
| macOS 12+ (Intel) | `softfern-tasks-macos-x86_64.zip` |

Each archive contains the desktop app (`softfern-tasks`) and the optional sync server (`softfern-tasks-api`), and has a matching `.sha256` file. The packages are plain archives: there is no installer or AppImage yet.

The Windows binaries are not code-signed, so SmartScreen may show a warning, and the macOS app is ad-hoc signed but not notarised. See [Installation](/docs/getting-started/installation#platform-notes) for first-launch steps.

On Linux, the app needs X11 or Wayland. To build from source you also need `libxkbcommon-dev` and `libwayland-dev`.

## Your data

Tasks are stored in a local SQLite database (`tasks.db`). Settings go to the platform configuration directory and the database, sign-in session and log to the platform data directory, for example `~/.config/softferntasks` and `~/.local/share/softferntasks` on Linux. The app shows the exact database path under **Settings → Data**.

To keep everything in one folder, for example for a portable setup, set the `SOFTFERN_TASKS_HOME` environment variable to a directory.

## Sync

Sync is optional and off until you sign in. The sync server is part of the repository and can be run with Docker:

```bash
git clone https://github.com/Softfern/Softfern-Tasks.git
cd Softfern-Tasks
docker compose up --build
```

This starts PostgreSQL and the server on `http://localhost:8080`, with interactive API documentation at `/docs`. In the desktop app, open **Settings → Account and sync**, enter the server address and create an account.

Changes made offline are kept and sent the next time the app synchronises. Conflicts are resolved per task, and the last change wins.

## Privacy

The desktop app sends nothing anywhere unless you sign in to a sync server you choose. Passwords are hashed with Argon2id on the server and are never stored by the app. The sign-in token is kept in a file that only your user account can read.

## Build from source

Requires Rust 1.94 or newer:

```bash
git clone https://github.com/Softfern/Softfern-Tasks.git
cd Softfern-Tasks
cargo install --path crates/desktop --locked
softfern-tasks
```
