---
title: Softfern Core
description: The shared Rust foundation for Softfern applications - design system, icons and configuration for Iced.
order: 5
---

Softfern Core is a small, modular foundation for local-first desktop software built with [Iced](https://iced.rs). It gives every Softfern application the same design system, icon set and recoverable configuration. It is a Rust library, so there is nothing to download from the Downloads page: you add it to a project with Cargo.

[crates.io](https://crates.io/crates/softfern-core) · [API documentation](https://docs.rs/softfern-core) · [Source code](https://github.com/Softfern/Softfern-Core)

## Crates

| Crate | Purpose |
|---|---|
| [`softfern-core`](https://crates.io/crates/softfern-core) | Facade crate with application metadata and optional re-exports |
| [`softfern-ui`](https://crates.io/crates/softfern-ui) | Themes, design tokens, accessibility settings and reusable components |
| [`softfern-icons`](https://crates.io/crates/softfern-icons) | 96 curated Hugeicons Stroke Rounded icons with cached Iced rendering |
| [`softfern-config`](https://crates.io/crates/softfern-config) | Typed JSON and TOML settings, validation, migrations and safe recovery |

## Installation

The default feature set of `softfern-core` is empty, so enable only what you use:

```toml
[dependencies]
softfern-core = { version = "0.1", features = ["ui", "config"] }
iced = "0.14"
```

| Feature | Enables |
|---|---|
| `ui` | `softfern-ui` and its themed components; also enables `icons` |
| `icons` | The bundled `softfern-icons` set |
| `config` | `softfern-config` and its JSON and TOML managers |
| `full` | `ui`, `icons` and `config` |

The sibling crates can also be used on their own, for example `softfern-ui = "0.1"`. No account or API key is needed to use the published crates.

## Example

```rust
use softfern_core::ui::theme::{Theme, ThemeMode};
use softfern_core::ui::{button, ButtonVariant};

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn view(theme: &Theme) -> iced::Element<'_, Message> {
    button(theme, "Save")
        .variant(ButtonVariant::Primary)
        .on_press(Message::Save)
        .into()
}

let theme = Theme::for_mode(ThemeMode::Dark);
```

The repository contains four runnable examples: `example-basic`, `example-components`, `example-settings` and `example-themes`. Run one with `cargo run -p example-components`.

## Design system

`softfern-ui` defines the tokens this website also uses:

- **Colour:** light and dark palettes with a fern-green accent (`#2F7044` in light mode, `#7CCB93` in dark mode) and a high-contrast variant.
- **Spacing:** a 4, 8, 12, 16, 24, 32 and 48 pixel scale.
- **Radius:** 6, 8, 12 and 16 pixels.
- **Typography:** the system font with roles from 12 to 32 pixels and semibold headings.
- **Motion:** 120, 180 and 320 millisecond durations, disabled by reduced motion.
- **Components:** buttons in primary, secondary, ghost and danger variants, inputs, settings layouts, toolbars, notifications and a sidebar.

## Configuration

`softfern-config` supports JSON and TOML, schema validation, ordered migrations, atomic writes, timestamped backups of corrupt files and platform-specific directories.

## Requirements and privacy

The minimum supported Rust version is 1.88. Softfern Core contains no telemetry, analytics, advertising, accounts or background network requests. Icons are compiled in and never downloaded at runtime.
