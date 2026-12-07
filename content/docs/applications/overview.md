---
title: Softfern applications
description: An overview of the applications and libraries Softfern publishes and the platforms they support.
order: 1
---

Softfern publishes three desktop applications and one Rust library. All three are open source under the MIT License and developed in the [Softfern GitHub organization](https://github.com/Softfern).

## Applications

| | Softfern Notes | Softfern Calc | Softfern Tasks |
|---|---|---|---|
| Purpose | Notes, sticky notes and Markdown | Calculator and unit converter | Tasks, projects and deadlines |
| Storage | Local SQLite database | Local JSON files | Local SQLite database |
| Network | Only when you check for updates or open a repository link | None | Only when you sign in to a sync server you choose |
| Windows | 10 and 11, x86_64 | 10 and 11, x86_64 | x86_64 |
| Linux | x86_64, X11 or Wayland, GTK 3 | x86_64, X11 or Wayland | x86_64, X11 or Wayland |
| macOS | 12 or newer, Apple silicon and Intel | 11 or newer, Apple silicon and Intel | 12 or newer, Apple silicon and Intel |
| Guide | [Softfern Notes](/docs/applications/softfern-notes) | [Softfern Calc](/docs/applications/softfern-calc) | [Softfern Tasks](/docs/applications/softfern-tasks) |

All three applications are written in Rust with the [Iced](https://iced.rs) toolkit and use native window decorations. None of them uses Electron, Tauri, a WebView, HTML or JavaScript.

## Library

[Softfern Core](/docs/applications/softfern-core) is the foundation the applications share. It is published on [crates.io](https://crates.io/crates/softfern-core) as four crates: `softfern-core`, `softfern-ui`, `softfern-icons` and `softfern-config`. It is a library for developers, not an application you install.

## Shared behaviour

Because the applications are built on Softfern Core, they behave consistently:

- Light, dark and system themes with an adjustable fern-green accent.
- Compact mode, reduced motion and high contrast.
- Settings stored as version-tolerant JSON with atomic writes. A damaged settings file is set aside with a `.corrupt-*` suffix and replaced with defaults instead of preventing the application from starting.
- No telemetry, analytics, accounts, advertising or automatic updates.

See [Configuration](/docs/applications/configuration) for where settings are stored, and [Troubleshooting](/docs/applications/troubleshooting) for common problems.
