---
title: API overview
description: The public, read-only Softfern API for applications, releases, downloads and documentation.
order: 1
---

The Softfern API provides the data behind this website: the application catalog, GitHub releases, download files with checksums, and the documentation index. It is a public, read-only JSON API that anyone may use.

## Base URL

```text
https://api.softfern.sumox.net/api/v1
```

All endpoints are versioned under `/api/v1`. Breaking changes will be made in a new version rather than in place. The OpenAPI 3.1 description is available at [`/api/v1/openapi.json`](https://api.softfern.sumox.net/api/v1/openapi.json).

## Quick start

```bash
curl https://api.softfern.sumox.net/api/v1/apps
curl "https://api.softfern.sumox.net/api/v1/downloads/softfern-notes?os=linux"
```

## Where the data comes from

- **Applications** come from a curated catalog maintained in the website repository. Not every repository in the Softfern GitHub organization is an application, so applications are listed explicitly.
- **Releases and download files** come from the official GitHub releases of each application's repository. The API synchronises them in the background, by default every 15 minutes, and serves them from its own database. Download URLs point directly at GitHub's release assets.
- **Checksums** come from GitHub's asset digests, or from the checksum files published with a release.
- **Documentation** is the Markdown in the website repository.

If GitHub is unreachable, the API keeps serving the last synchronised data. `releases_synced_at` in [`/config`](/docs/api/endpoints#site-configuration) and [`/ready`](/docs/api/endpoints#health-and-readiness) tells you when the data was last refreshed.

## Conventions

- Responses are JSON (`application/json`) encoded as UTF-8.
- Single resources are wrapped in `data`; lists are wrapped in `data`, and paginated lists add `pagination`.
- Timestamps are ISO 8601 in UTC, for example `2026-11-20T14:03:11Z`.
- Field names use `snake_case`. Optional fields are present with a `null` value rather than omitted.
- Unknown query parameters are rejected with `400 Bad Request`, so typos do not go unnoticed.
- Errors share one format, described in [Error handling](/docs/api/errors).

### Pagination

Paginated endpoints accept `page` (starting at 1) and `per_page` (1 to 100, default 20):

```json
{
  "data": [],
  "pagination": { "page": 1, "per_page": 20, "total": 2, "total_pages": 1 }
}
```

### Caching

Successful responses include a `Cache-Control` header with a short public lifetime, typically 60 seconds for releases and downloads and up to an hour for documentation. Responses are compressed with gzip when the client sends `Accept-Encoding: gzip`.

### Cross-origin requests

`GET`, `HEAD` and `OPTIONS` requests are allowed from the configured website origins. Server-side clients are not affected by CORS.

## Rate limits

Public endpoints are limited per client IP address, by default to 120 requests per minute. Exceeding the limit returns `429 Too Many Requests` with a `Retry-After` header giving the number of seconds to wait. `/health`, `/ready` and `/openapi.json` are not rate limited.

Please cache responses where you can; the data changes only when a new release is published.

## Next

- [Authentication](/docs/api/authentication)
- [Endpoints](/docs/api/endpoints)
- [Error handling](/docs/api/errors)
