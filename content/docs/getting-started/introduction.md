---
title: Introduction
description: What Softfern is, which software it publishes, and how this documentation is organised.
order: 1
---

Softfern builds simple, lightweight and open-source software for everyday use. Every project is developed in the open in the [Softfern GitHub organization](https://github.com/Softfern) and released under the MIT License.

## What Softfern publishes

| Project | Type | Description |
|---|---|---|
| [Softfern Notes](/apps/softfern-notes) | Desktop application | A private, offline-first notes application with sticky notes and a Markdown editor. |
| [Softfern Calc](/apps/softfern-calc) | Desktop application | A native calculator with standard, scientific and programmer modes and a unit converter. |
| [Softfern Tasks](/apps/softfern-tasks) | Desktop application | A task manager with projects, deadlines, priorities and optional self-hosted sync. |
| [Softfern Core](/apps/softfern-core) | Rust library | The shared design system, icon set and configuration library the applications are built on. |

The applications are native desktop programs written in Rust with the [Iced](https://iced.rs) GUI toolkit. They do not embed a browser engine, so there is no Electron, Tauri or WebView involved.

## Principles

- **Private by default.** No accounts, telemetry, analytics or advertising. Your data stays on your computer.
- **Offline first.** Applications work without a network connection. Softfern Notes only uses the network when you explicitly check for updates or open a repository link, Softfern Tasks only when you sign in to a sync server you choose, and Softfern Calc has no network access at all.
- **Consistent.** Applications share the Softfern Core design system: the fern-green accent, light and dark themes, typography, spacing, controls and icons.
- **Accessible.** Reduced motion, high contrast, larger text, visible focus and keyboard operation are built into the shared design system.

## How this documentation is organised

- **Getting Started** covers [installation](/docs/getting-started/installation) and your [first steps](/docs/getting-started/first-steps).
- **Applications** has a guide for each project, plus [configuration](/docs/applications/configuration) and [troubleshooting](/docs/applications/troubleshooting).
- **Development** explains how to [contribute](/docs/development/contributing) and [build from source](/docs/development/building-from-source).
- **API** documents the public, read-only [Softfern API](/docs/api/overview) that powers this website.

## Getting help

Each project has an issue tracker on GitHub. Use it to report bugs or suggest features, and include your operating system, the application version and the steps to reproduce the problem. Security issues should be reported privately through the repository's security advisory feature instead of a public issue.
