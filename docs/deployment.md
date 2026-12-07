# Deploying to Dokploy

The Softfern website runs as three independent services in one Dokploy project:

| Service | Dokploy type | Source | Public domain |
|---|---|---|---|
| PostgreSQL | Database (PostgreSQL 16) | — | None (internal only) |
| API | Application | `services/api/Dockerfile` | `api.softfern.sumox.net` |
| Website | Application | `apps/web/Dockerfile` | `softfern.sumox.net` |

Traefik, which Dokploy manages, terminates HTTPS and obtains Let's Encrypt certificates. The website calls the API over Dokploy's internal Docker network; browsers never need to reach the database, and the database has no public port.

```text
Browser ──HTTPS──▶ Traefik ──▶ softfern-web :3000 ──http (internal)──▶ softfern-api :8080 ──▶ postgres :5432
                       └─────▶ softfern-api :8080 (public, read-only API)
```

Each service can be redeployed on its own. The API applies database migrations when it starts.

## Before you start

- A Dokploy server, with DNS `A`/`AAAA` records for `softfern.sumox.net` and `api.softfern.sumox.net` pointing at it.
- Dokploy connected to GitHub (Settings → Git providers) with access to this repository.
- Optional: a fine-grained GitHub token with **no permissions** (public repositories only). It raises the GitHub API limit from 60 to 5,000 requests per hour.

Create a project, for example `softfern`, and add the services below to it.

## 1. PostgreSQL

1. **Create service → Database → PostgreSQL.** Name it `softfern-postgres`, use the `postgres:16` image, database `softfern`, user `softfern`, and a generated password.
2. Leave **External port** empty. The database is then reachable only from other services on the Dokploy network.
3. Deploy it. Dokploy stores the data in a persistent Docker volume.
4. Copy the **Internal connection URL** from the database's page. It has the form `postgresql://softfern:<password>@<internal-host>:5432/softfern`. Use the hostname Dokploy shows; do not use a container IP address, which changes between deployments.

### Backups

Under the database's **Backups** tab, add an S3-compatible destination and schedule daily backups. Test a restore before relying on them. The database only caches data that can be re-synchronised from GitHub and the catalog, so losing it is recoverable, but backups make recovery instant.

## 2. API

1. **Create service → Application.** Name it `softfern-api`.
2. **Source:** GitHub, this repository, branch `main`.
3. **Build type:** Dockerfile. **Dockerfile path:** `services/api/Dockerfile`. **Docker context path:** `.` (the repository root; the build needs `content/docs`).
4. **Environment** (Environment tab):

   ```env
   DATABASE_URL=postgresql://softfern:<password>@<internal-host>:5432/softfern
   SITE_URL=https://softfern.sumox.net
   PUBLIC_API_URL=https://api.softfern.sumox.net
   CORS_ALLOWED_ORIGINS=https://softfern.sumox.net
   TRUST_PROXY_HEADERS=true
   GITHUB_ORG=Softfern
   GITHUB_TOKEN=
   GITHUB_SYNC_INTERVAL_SECS=900
   RATE_LIMIT_PER_MINUTE=120
   ADMIN_TOKEN=
   RUST_LOG=info
   ```

   `TRUST_PROXY_HEADERS=true` makes rate limiting use the client address that Traefik passes in `X-Real-IP`. Set it only when the API is behind Traefik. Set `ADMIN_TOKEN` (at least 32 random characters, e.g. `openssl rand -hex 32`) only if you want `POST /api/v1/admin/sync`.

5. **Domains:** add `api.softfern.sumox.net`, container port `8080`, HTTPS enabled, certificate provider Let's Encrypt.
6. Deploy. The container's health check runs `softfern-api healthcheck`. Check `https://api.softfern.sumox.net/api/v1/ready`.
7. Note the application's **App Name** in its General tab (for example `softfern-api-x1y2z3`). This is its hostname on the internal network.

## 3. Website

1. **Create service → Application.** Name it `softfern-web`.
2. **Source:** GitHub, this repository, branch `main`.
3. **Build type:** Dockerfile. **Dockerfile path:** `apps/web/Dockerfile`. **Docker context path:** `.`
4. **Build arguments** (Environment tab → Build-time arguments). These are public and inlined into the browser bundle:

   ```env
   NEXT_PUBLIC_SITE_URL=https://softfern.sumox.net
   NEXT_PUBLIC_API_URL=https://api.softfern.sumox.net
   ```

5. **Environment** (runtime):

   ```env
   API_INTERNAL_URL=http://<api-app-name>:8080
   API_REVALIDATE_SECONDS=300
   ```

   `<api-app-name>` is the App Name from step 2.7.

   The logo and favicons are the Softfern GitHub avatar, fetched by the website at runtime from `github.com` and `avatars.githubusercontent.com`. Each deployment starts with an empty cache, so a new avatar appears on the next deploy (or within an hour). Without outbound internet access the built-in fern icon is shown. Server-side requests then stay on the internal network and are not rate limited, because the API exempts private network addresses.

6. **Domains:** add `softfern.sumox.net`, container port `3000`, HTTPS enabled, Let's Encrypt.
7. Deploy. The health check calls `/healthz`, which does not depend on the API.

## Automatic deployments

Choose one of these:

- **Dokploy auto-deploy:** enable **Auto Deploy** on both applications. To avoid rebuilding both on every push, set **Watch Paths** to `services/api/**`, `content/docs/**` and `Cargo.*` for the API, and `apps/web/**`, `packages/**`, `content/**` and `pnpm-lock.yaml` for the website.
- **After CI:** `.github/workflows/deploy.yml` triggers both applications' deploy webhooks after the CI workflow succeeds on `main`. Copy each application's **Webhook URL** (Deployments tab) into the repository secrets `DOKPLOY_API_WEBHOOK_URL` and `DOKPLOY_WEB_WEBHOOK_URL`, and leave Auto Deploy off. The workflow skips itself when the secrets are missing.

## Refreshing releases immediately

The API checks GitHub every `GITHUB_SYNC_INTERVAL_SECS` (15 minutes by default). To publish a release on the site sooner, call the admin endpoint from the application's release workflow:

```bash
curl -fsS -X POST -H "Authorization: Bearer $SOFTFERN_ADMIN_TOKEN" \
  https://api.softfern.sumox.net/api/v1/admin/sync
```

The website caches API responses for `API_REVALIDATE_SECONDS` (5 minutes by default), so a new release appears within that time after the sync.

## Updating the application list

Applications come from `services/api/catalog/applications.toml`, which is compiled into the API. Edit it and redeploy the API. To change the catalog without a rebuild, mount a file into the container (Dokploy → Advanced → Volumes / File mounts) and set `CATALOG_PATH` to its path.

## Security checklist

- The database has no external port.
- Secrets (`DATABASE_URL`, `GITHUB_TOKEN`, `ADMIN_TOKEN`) are set only as runtime environment variables of the API. None of them are build arguments, and the website has no secrets.
- Both containers run as non-root users. The API image is distroless and contains no shell.
- HTTPS is enforced by Traefik. Both services send HSTS, `nosniff`, frame-denial and referrer headers; the website also sends a Content Security Policy.
- Logs contain the request method, path, status, latency and request ID, but no headers, query strings or tokens.

## Troubleshooting

| Symptom | Check |
|---|---|
| API restarts on start-up | `DATABASE_URL` uses the internal hostname from the database page; the API waits up to 60 seconds for the database |
| `/ready` returns 503 | Database health and credentials |
| Website shows "… could not be loaded" | `API_INTERNAL_URL` uses the API's App Name and port `8080`, and both services are in the same Dokploy project network |
| No releases appear | API logs for `release synchronisation failed`; GitHub rate limits (set `GITHUB_TOKEN`); `releases_synced_at` in `/api/v1/config` |
| Browser CORS errors calling the API | `CORS_ALLOWED_ORIGINS` contains the exact site origin, with no trailing slash |
| All visitors share one rate limit | `TRUST_PROXY_HEADERS=true` is set |
