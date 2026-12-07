---
title: Contributing
description: How to report issues, propose changes and open pull requests for Softfern projects.
order: 1
---

Softfern projects are developed in the open, and contributions are welcome: bug reports, documentation fixes, translations of ideas into issues, and code.

## Repositories

| Repository | Contents |
|---|---|
| [Softfern-Notes](https://github.com/Softfern/Softfern-Notes) | The Softfern Notes desktop application |
| [Softfern-Calc](https://github.com/Softfern/Softfern-Calc) | The Softfern Calc desktop application |
| [Softfern-Tasks](https://github.com/Softfern/Softfern-Tasks) | The Softfern Tasks desktop application and its sync server |
| [Softfern-Core](https://github.com/Softfern/Softfern-Core) | The shared design system, icons and configuration crates |
| [Softfern-Website](https://github.com/Softfern/Softfern-Website) | This website and its API |

Read the repository's `CONTRIBUTING.md` and code of conduct, where present, before opening a pull request.

## Reporting issues

Search existing issues first. A good bug report includes the version, your operating system, the steps to reproduce the problem, what you expected to happen and what happened instead. Relevant log lines help; check them for personal information first.

**Security vulnerabilities must not be reported in public issues.** Use the repository's private security advisory feature (**Security → Report a vulnerability** on GitHub).

## Making a change

1. Open or comment on an issue for anything larger than a small fix, so the approach can be agreed before you invest time.
2. Fork the repository and create a branch from `main`.
3. Make focused commits with clear messages.
4. Run the project's checks locally (see below).
5. Open a pull request that explains what changed and why, and links the issue.

Keep pull requests small and focused. Changes to behaviour should include tests, and user-facing changes should update the documentation and changelog where the project keeps one.

## Checks

The Rust applications and Softfern Core run the same checks in CI:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

Softfern Core runs them across the whole workspace (`--workspace`) and also builds its documentation with `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`.

For this website, see [Development environment](/docs/development/development-environment#checks).

## Principles for changes

Contributions should fit the Softfern principles:

- No telemetry, analytics, accounts, advertising or background network activity.
- Work offline; any network access must be explicit and optional.
- Use the Softfern Core design system and icons rather than custom styling.
- Keep accessibility features (keyboard operation, reduced motion, high contrast, visible focus) working.

## License

Softfern projects are released under the MIT License. By contributing, you agree that your contribution is licensed under the same terms.
