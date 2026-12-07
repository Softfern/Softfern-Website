---
title: Building from source
description: Build Softfern Notes, Softfern Calc and Softfern Core from source with Cargo.
order: 2
---

All Softfern applications are standard Cargo projects. You need a stable Rust toolchain (1.88 or newer; 1.94 or newer for Softfern Tasks), which you can install with [rustup](https://rustup.rs).

## Softfern Notes

Softfern Notes bundles SQLite, so it also needs a C toolchain (for example Build Tools for Visual Studio on Windows, Xcode Command Line Tools on macOS, or `build-essential` on Debian and Ubuntu).

```bash
git clone https://github.com/Softfern/Softfern-Notes
cd Softfern-Notes
cargo build --release
```

The executable is written to `target/release/softfern-notes` (`softfern-notes.exe` on Windows).

On Linux, system tray support needs the GTK 3 development libraries:

```bash
sudo apt-get install libgtk-3-dev libayatana-appindicator3-dev libxdo-dev
```

## Softfern Calc

On Debian or Ubuntu, install the native windowing libraries first:

```bash
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-xcb-dev \
  libxkbcommon-x11-dev libxcb-randr0-dev libxcb-xfixes0-dev \
  libxcb-shape0-dev libxcb-xkb-dev libxcb-icccm4-dev \
  libxcb-keysyms1-dev libxcb-render-util0-dev libxcb-util-dev
```

Then build:

```bash
git clone https://github.com/Softfern/Softfern-Calc.git
cd Softfern-Calc
cargo build --release
```

The executable is written to `target/release/softfern-calc` (`softfern-calc.exe` on Windows).

## Softfern Tasks

Softfern Tasks needs Rust 1.94 or newer. On Linux, install `libxkbcommon-dev` and `libwayland-dev` first.

```bash
git clone https://github.com/Softfern/Softfern-Tasks.git
cd Softfern-Tasks
cargo build --release -p softfern-tasks
```

The optional sync server is built with `cargo build --release -p softfern-tasks-api`, or run with `docker compose up --build`.

## Softfern Core

Softfern Core is a library workspace. Build and test everything, or run one of the examples:

```bash
git clone https://github.com/Softfern/Softfern-Core
cd Softfern-Core
cargo test --workspace --all-features
cargo run -p example-components
```

The examples use Iced's software renderer, so they run without a GPU.

## Running the tests

In any of the repositories:

```bash
cargo test --all-features
```

## Release packages

Official packages (installers, AppImages and macOS app bundles) are produced by each repository's release workflow on GitHub Actions after the same checks pass on Windows, Linux and macOS. Building with `cargo build --release` gives you the executable only; it does not create installers.
