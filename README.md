<p align="center">
  <img src="https://github.com/Softfern.png?size=200" width="100" alt="Softfern" />
</p>

<h1 align="center">Softfern Website</h1>

<p align="center">
  The public website and API for <a href="https://softfern.sumox.net">softfern.sumox.net</a>.
</p>

<p align="center"><em>Simple software for everyone.</em></p>

---

This repository contains the Softfern website: application pages, downloads, release notes and documentation for the open-source software published in the [Softfern GitHub organization](https://github.com/Softfern).

- **Website** (`apps/web`): Next.js App Router, React, TypeScript and Tailwind CSS, rendered on the server. It uses the Softfern design system's colours, spacing, typography and Hugeicons, recreated from [`softfern-ui`](https://crates.io/crates/softfern-ui).
- **API** (`services/api`): Rust with Axum, Tokio, SQLx and PostgreSQL. It serves a versioned, read-only REST API at `/api/v1` and keeps a cache of GitHub releases in PostgreSQL.

All release and download information comes from the official GitHub releases of each application. Nothing is invented: an application without a published release shows that it has none, and every download link points to a real GitHub release asset.

## Features

- Home page with the application overview, principles and latest releases.
- Application pages with features, genuine screenshots, platform support, requirements and installation guides.
- Downloads with operating system and architecture detection, recommended packages and SHA-256 checksums.
- Paginated release notes, with sanitised Markdown rendering of GitHub release bodies.
- Documentation with sidebar navigation, breadcrumbs, a table of contents, previous and next links, syntax highlighting and copy buttons.
- Global search (<kbd>Ctrl</kbd>/<kbd>⌘</kbd> + <kbd>K</kbd> or <kbd>/</kbd>) across applications, documentation, downloads and releases.
- Light, dark and system themes, reduced motion and high contrast support, keyboard navigation and visible focus.
- SEO: per-page metadata, canonical URLs, Open Graph and Twitter cards, a generated Open Graph image, sitemap, robots, web manifest and JSON-LD.
- API with validation, consistent JSON errors, pagination, CORS, per-IP rate limiting, structured logging, request IDs, security headers, migrations and an OpenAPI 3.1 description.
- Background GitHub synchronisation with ETags, rate-limit backoff and checksum discovery. GitHub tokens never leave the API server.

## Repository structure

```text
.
├── apps/web/                 Next.js website
│   ├── public/apps/          Application icons and screenshots
│   └── src/
│       ├── app/              Routes (App Router)
│       ├── components/       UI components and vendored Hugeicons
│       └── lib/              API client, docs loader, Markdown, search, SEO
├── services/api/             Rust API
│   ├── catalog/              Curated application catalog (applications.toml)
│   ├── migrations/           SQL migrations
│   ├── src/                  Routes, database access, GitHub sync, configuration
│   └── tests/                Integration tests (PostgreSQL + mocked GitHub)
├── packages/shared/          TypeScript types mirroring the API models
├── content/docs/             Documentation (Markdown), used by the website and API
├── docs/                     Deployment guide
├── docker-compose.yml        PostgreSQL, API and website
├── docker-compose.dev.yml    Development override (PostgreSQL on localhost)
├── Cargo.toml                Rust workspace
├── pnpm-workspace.yaml       pnpm workspace
└── .github/workflows/        CI and deployment
```

## Quick start

Requirements: Node.js 22+, pnpm 10 (`corepack enable`), Rust stable 1.94+, and Docker or PostgreSQL 16.

```bash
pnpm install
docker compose -f docker-compose.yml -f docker-compose.dev.yml up -d postgres
cp services/api/.env.example services/api/.env
cp apps/web/.env.example apps/web/.env.local
```

Start the API (it applies migrations and loads the catalog on start-up):

```bash
cargo run -p softfern-api
```

Start the website in another terminal:

```bash
pnpm dev
```

Open http://localhost:3000. The API runs on http://localhost:8080.

### Running everything in Docker

```bash
cp .env.example .env
docker compose up -d --build
```

Set `POSTGRES_PASSWORD` in `.env` first. PostgreSQL is only reachable on the internal Docker network.

## Commands

| Command | Description |
|---|---|
| `pnpm dev` | Website development server |
| `pnpm build` | Production build of the website |
| `pnpm start` | Serve the production build |
| `pnpm lint` | ESLint |
| `pnpm typecheck` | TypeScript type check |
| `pnpm test` | Vitest unit tests |
| `cargo run -p softfern-api` | Run the API (`serve` is the default command) |
| `cargo run -p softfern-api -- migrate` | Apply database migrations and exit |
| `cargo fmt --all --check` | Check Rust formatting |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | Rust lints |
| `cargo test --workspace` | Rust tests; set `TEST_DATABASE_URL` to include integration tests |

Integration tests create and drop a temporary database per test:

```bash
TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5432/postgres cargo test --workspace
```

## Environment variables

### API (`services/api`)

| Variable | Default | Description |
|---|---|---|
| `DATABASE_URL` | — (required) | PostgreSQL connection URL |
| `DATABASE_MAX_CONNECTIONS` | `10` | Connection pool size |
| `RUN_MIGRATIONS` | `true` | Apply migrations on start-up |
| `API_HOST` | `0.0.0.0` | Listen address |
| `API_PORT` | `8080` | Listen port (falls back to `PORT`) |
| `SITE_URL` | `https://softfern.sumox.net` | Public website URL, used in links and documentation metadata |
| `PUBLIC_API_URL` | `https://api.softfern.sumox.net` | Public API URL, used in the OpenAPI description |
| `CORS_ALLOWED_ORIGINS` | `SITE_URL` | Comma-separated browser origins allowed to call the API |
| `GITHUB_ORG` | `Softfern` | Default repository owner for catalog entries |
| `GITHUB_TOKEN` | — | Optional token for higher GitHub rate limits. Server-side only |
| `GITHUB_API_URL` | `https://api.github.com` | GitHub API base URL (overridden in tests) |
| `GITHUB_SYNC_ENABLED` | `true` | Run the background release synchronisation |
| `GITHUB_SYNC_INTERVAL_SECS` | `900` | Seconds between synchronisations (minimum 60) |
| `RATE_LIMIT_PER_MINUTE` | `120` | Requests per minute per client IP; private networks are exempt |
| `TRUST_PROXY_HEADERS` | `false` | Use `X-Real-IP`/`X-Forwarded-For` for the client IP (enable behind Traefik) |
| `ADMIN_TOKEN` | — | Enables `POST /api/v1/admin/sync`; at least 32 characters |
| `CATALOG_PATH` | — | Replace the bundled catalog with this file |
| `LOG_FORMAT` | `json` | `json` or `pretty` |
| `RUST_LOG` | `info` | Log filter |

### Website (`apps/web`)

| Variable | When | Description |
|---|---|---|
| `NEXT_PUBLIC_SITE_URL` | Build | Canonical site URL (default `https://softfern.sumox.net`) |
| `NEXT_PUBLIC_API_URL` | Build | Public API URL (default `https://api.softfern.sumox.net`) |
| `API_INTERNAL_URL` | Runtime | API URL for server-side requests, e.g. the internal Docker hostname `http://softfern-api:8080`. Falls back to `NEXT_PUBLIC_API_URL` |
| `API_REVALIDATE_SECONDS` | Runtime | Cache lifetime for API responses (default `300`) |
| `SOFTFERN_CONTENT_DIR` | Runtime | Documentation directory (set in the Docker image) |
| `SOFTFERN_LOGO_URL` | Runtime | Optional logo source; defaults to the GitHub organization avatar `https://github.com/Softfern.png` |

The website holds no secrets. `NEXT_PUBLIC_*` values are public by design.

## API

The API is documented on the website under [API](https://softfern.sumox.net/docs/api/overview), and its OpenAPI description is served at `/api/v1/openapi.json`.

| Endpoint | Description |
|---|---|
| `GET /api/v1/health`, `/ready` | Liveness and readiness |
| `GET /api/v1/apps`, `/apps/{slug}` | Applications and libraries |
| `GET /api/v1/downloads`, `/downloads/{app}` | Latest release files with checksums |
| `GET /api/v1/releases`, `/releases/{app}`, `/releases/{app}/{version}` | Releases (paginated) |
| `GET /api/v1/docs`, `/docs/categories` | Documentation index |
| `GET /api/v1/config` | Public site configuration |

## How data flows

1. The API loads the curated catalog (`services/api/catalog/applications.toml`) into PostgreSQL on start-up. Only repositories listed there are presented as applications.
2. A background task fetches each application's GitHub releases, classifies the assets by platform and package type, reads checksums from GitHub's asset digests or published checksum files, and stores everything in PostgreSQL.
3. API endpoints read only from PostgreSQL, so they stay fast and keep working when GitHub is unavailable or rate limited.
4. The website requests the API from the server, caches responses in the Next.js data cache, and revalidates them in the background.
5. The logo, favicons, web manifest icons and Open Graph image use the Softfern GitHub organization avatar. The website fetches it on the server and serves it from `/brand/*`, so every deployment shows the current avatar, and it is refreshed hourly. If GitHub is unreachable, the built-in fern icon is used.

To add an application, add it to the catalog, add its icon and screenshots under `apps/web/public/apps/<slug>/`, and deploy the API.

## Deployment

The site is designed for [Dokploy](https://dokploy.com) with three independently deployable services: PostgreSQL (internal only), the API and the website, with Traefik providing HTTPS. See [docs/deployment.md](docs/deployment.md).

## Contributing

Contributions are welcome. See the [contributing guide](https://softfern.sumox.net/docs/development/contributing) and [development environment](https://softfern.sumox.net/docs/development/development-environment). Report security issues privately through GitHub security advisories.

## License

[MIT](LICENSE) © 2026 Softfern.

Icons are from the free [Hugeicons](https://hugeicons.com/) Stroke Rounded set (MIT), vendored with their license in `apps/web/src/components/icons/svg`.
