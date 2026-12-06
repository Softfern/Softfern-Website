---
title: Development environment
description: Run the Softfern website and API locally, and the checks used in CI.
order: 3
---

This page describes how to work on the [Softfern website](https://github.com/Softfern/Softfern-Website): a Next.js frontend and a Rust API in one repository.

## Repository layout

| Path | Contents |
|---|---|
| `apps/web` | Next.js frontend (App Router, TypeScript, Tailwind CSS) |
| `services/api` | Rust API (Axum, Tokio, SQLx, PostgreSQL) |
| `packages/shared` | TypeScript types shared by the frontend, mirroring the API models |
| `content/docs` | This documentation, as Markdown |
| `services/api/catalog/applications.toml` | The list of applications the site presents |
| `docs` | Deployment and operations guides |

## Requirements

- Node.js 22 or newer and pnpm 10 (`corepack enable` installs the pinned version)
- Rust stable, 1.94 or newer
- PostgreSQL 16, or Docker to run it in a container

## First run

Install dependencies:

```bash
pnpm install
```

Start PostgreSQL. With Docker, the development override publishes it on `127.0.0.1:5432`:

```bash
docker compose -f docker-compose.yml -f docker-compose.dev.yml up -d postgres
```

Copy the example environment files and adjust them if needed:

```bash
cp services/api/.env.example services/api/.env
cp apps/web/.env.example apps/web/.env.local
```

Start the API. It waits for the database, applies migrations, loads the application catalog and starts the GitHub release sync:

```bash
cargo run -p softfern-api
```

In another terminal, start the website:

```bash
pnpm dev
```

The website runs at `http://localhost:3000` and the API at `http://localhost:8080`.

## GitHub data

The API reads releases from the public GitHub API. Without a token, GitHub allows 60 requests per hour, which is enough for local development. To raise the limit, set `GITHUB_TOKEN` in `services/api/.env` to a fine-grained token with no extra permissions; it is used only by the API and never sent to the browser. Set `GITHUB_SYNC_ENABLED=false` to work fully offline.

## Adding an application

Applications are not discovered automatically: not every repository in the organization is an application. To add one, add an entry to `services/api/catalog/applications.toml` with its repository, platforms and installation guides, add its icon and screenshots under `apps/web/public/apps/<slug>/`, and restart the API. Releases and download files are then read from the repository's GitHub releases.

## Documentation

Each Markdown file in `content/docs/<category>/` becomes a page. Files start with front matter:

```yaml
---
title: Page title
description: One sentence used in search results and metadata.
order: 1
---
```

Categories are folders with a `_category.json` file containing a `title` and an `order`.

## Checks

These are the checks CI runs.

Frontend:

```bash
pnpm lint
pnpm typecheck
pnpm test
pnpm build
```

API:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

The API's integration tests need a PostgreSQL server. They create and drop a temporary database for each test and are skipped unless `TEST_DATABASE_URL` is set:

```bash
TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/postgres cargo test --workspace
```
