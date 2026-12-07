---
title: First steps
description: Where your data is stored, how to adjust appearance and accessibility, and how to stay up to date.
order: 3
---

Softfern applications are ready to use as soon as they start. There is no account to create and nothing to configure first.

## Your data stays local

Notes, calculation history and settings are stored in your operating system's application data directory.

| Application | Windows | Linux | macOS |
|---|---|---|---|
| Softfern Notes | `%APPDATA%\softfern-notes` | `~/.local/share/softfern-notes` | `~/Library/Application Support/softfern-notes` |
| Softfern Calc | `%APPDATA%\softfern-calc` | `~/.local/share/softfern-calc` | `~/Library/Application Support/softfern-calc` |

Softfern Tasks keeps its database in the platform data directory (for example `~/.local/share/softferntasks` on Linux) and shows the exact path under **Settings → Data**.

On Linux, Softfern Notes and Softfern Calc use `$XDG_DATA_HOME` instead of `~/.local/share` when it is set. Upgrading an application keeps these locations, so your data is preserved.

## Appearance and accessibility

The applications use the Softfern Core design system and share the same appearance options in their settings:

- **Theme:** light, dark, or follow the system.
- **Accent:** the fern-green accent can be adjusted.
- **Compact mode** for denser layouts.
- **Reduced motion** and **high contrast**.

Softfern Calc additionally offers interface scaling, key spacing and larger text.

## Keyboard

All applications can be operated from the keyboard. Softfern Notes has customisable shortcuts that work while one of its windows has focus; it does not register system-wide shortcuts. Softfern Calc supports the full keyboard and numeric keypad, and in Softfern Tasks F1 lists every shortcut.

## Staying up to date

New versions are announced on the [Releases](/releases) page and published on GitHub.

- **Softfern Notes** has an optional update check. It only connects to the network when you choose it.
- **Softfern Calc** and **Softfern Tasks** do not check for updates. Download new versions from the [Downloads](/downloads) page.

There is no automatic updater: installing a new version is always your decision.

## Next

- Read the guide for [Softfern Notes](/docs/applications/softfern-notes), [Softfern Calc](/docs/applications/softfern-calc) or [Softfern Tasks](/docs/applications/softfern-tasks).
- If something does not work as expected, see [Troubleshooting](/docs/applications/troubleshooting).
