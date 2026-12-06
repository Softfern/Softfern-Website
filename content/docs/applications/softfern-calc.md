---
title: Softfern Calc
description: A native calculator with standard, scientific and programmer modes, a unit converter and local history.
order: 3
---

Softfern Calc is a native desktop calculator for Windows, Linux and macOS. It has no network access and no background services; settings and history stay on your computer.

[Download Softfern Calc](/downloads?app=softfern-calc) · [Source code](https://github.com/Softfern/Softfern-Calc) · [Release history](/releases?app=softfern-calc)

## Modes

- **Standard:** arithmetic, percentages, square roots, squares, reciprocals, parentheses, signs and five memory functions.
- **Scientific:** trigonometric and inverse trigonometric functions, logarithms, exponents, factorials, constants, degrees and radians, and scientific notation.
- **Programmer:** binary, octal, decimal and hexadecimal input, bitwise AND, OR, XOR and NOT, shifts, 8/16/32/64-bit word sizes and signed display.
- **Unit converter:** offline conversions for length, area, volume, weight, temperature, speed, time, energy, pressure, digital storage and angles.

History is searchable and can be reused, deleted or exported. You can turn history off in settings.

## Precision

Basic arithmetic uses decimal arithmetic with 28 digits of precision. Scientific functions use 64-bit floating point internally and are accurate to roughly 15 significant digits. Programmer arithmetic is fixed-width and wraps at the selected word size. Results are rounded to the precision configured in settings.

## Installation

| Platform | Packages |
|---|---|
| Windows 10/11 (x86_64) | `softfern-calc-windows-x86_64-setup.exe` (per-user installer), `softfern-calc-windows-x86_64.zip` (portable), `softfern-calc-windows-x86_64.exe` (standalone) |
| Linux (x86_64) | `softfern-calc-linux-x86_64.AppImage`, `softfern-calc-linux-x86_64.tar.gz` |
| macOS 11+ (Apple silicon) | `softfern-calc-macos-aarch64.zip` |
| macOS 11+ (Intel) | `softfern-calc-macos-x86_64.zip` |

Every file has a matching `.sha256` file, and each release includes a combined `SHA256SUMS.txt`. To verify all downloads at once on Linux or macOS:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt
```

The macOS builds are ad-hoc signed but not notarised. See [Installation](/docs/getting-started/installation#macos) for first-launch steps.

## Appearance and accessibility

- Light, dark and system themes with a configurable accent.
- Interface scaling, compact mode and key spacing.
- Reduced motion, high contrast, larger text and visible focus.
- Full keyboard and numeric keypad operation.

## Your data

Settings (`config.json`), history (`history.json`) and the log (`softfern-calc.log`) are stored in the `softfern-calc` folder in your [application data directory](/docs/applications/configuration#data-locations).

## Known limitations

- Graphing is not included yet.
- There is no cloud sync, account system, automatic updater or plugin system.
- The Windows installer is per-user; there is no machine-wide MSI package.
- Linux packages target x86_64 distributions with a reasonably recent glibc and graphics stack.
