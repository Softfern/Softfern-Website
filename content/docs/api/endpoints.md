---
title: Endpoints
description: Reference for every Softfern API endpoint, with parameters and example responses.
order: 3
---

All paths are relative to `https://api.softfern.sumox.net/api/v1`. The machine-readable reference is [`/openapi.json`](https://api.softfern.sumox.net/api/v1/openapi.json).

| Method | Path | Description |
|---|---|---|
| GET | `/health` | Liveness check |
| GET | `/ready` | Readiness check, including the database |
| GET | `/apps` | All applications and libraries |
| GET | `/apps/{slug}` | One application |
| GET | `/downloads` | Latest download files for every application |
| GET | `/downloads/{app}` | Download files for one application |
| GET | `/releases` | Releases of all applications, newest first |
| GET | `/releases/{app}` | Releases of one application |
| GET | `/releases/{app}/{version}` | One release with its notes and files |
| GET | `/docs` | Documentation pages |
| GET | `/docs/categories` | Documentation categories |
| GET | `/config` | Public site configuration |
| GET | `/openapi.json` | OpenAPI description |
| POST | `/admin/sync` | Schedule a release sync ([authenticated](/docs/api/authentication)) |

## Health and readiness

### `GET /health`

Returns `200` whenever the process is serving requests. Use it as a liveness probe.

```json
{ "status": "ok", "version": "0.1.0" }
```

### `GET /ready`

Returns `200` when the database is reachable, and `503` otherwise. Use it as a readiness probe.

```json
{ "status": "ready", "database": "ok", "releases_synced_at": "2026-12-06T09:15:02Z" }
```

`releases_synced_at` is `null` until the first successful GitHub sync.

## Applications

### `GET /apps`

| Parameter | Type | Description |
|---|---|---|
| `kind` | `application` or `library` | Only return entries of this kind |

Returns `{ "data": [Application] }`.

### `GET /apps/{slug}`

Returns `{ "data": Application }`, or `404` if the slug is unknown.

An application has these fields:

| Field | Type | Description |
|---|---|---|
| `slug` | string | Identifier used in URLs, e.g. `softfern-notes` |
| `name`, `tagline`, `description` | string | Display text |
| `kind` | `application` or `library` | |
| `status` | `active`, `maintenance`, `experimental` or `archived` | |
| `repository` | object | `url`, `owner` and `name` of the GitHub repository |
| `homepage` | string or null | Project homepage, if separate from the repository |
| `license` | string | SPDX identifier |
| `icon` | string | Path of the icon on the website |
| `docs_path` | string or null | Path of the documentation page on the website |
| `features` | string[] | Feature list |
| `platforms` | Platform[] | `os`, `architectures`, `minimum_version` and `notes` |
| `screenshots` | object[] | `src`, `alt`, `width`, `height` and optional `caption` |
| `requirements` | object[] | `label` and `value` |
| `installation` | object[] | Per-platform guides: `id`, `title` and Markdown `instructions` |
| `packages` | object[] | Published crates, for libraries |
| `latest_release` | ReleaseSummary or null | The newest stable release (or newest prerelease if there is no stable one); `null` before the first release |

## Downloads

Download entries contain the files of the latest release: the newest stable release, or the newest prerelease when an application has no stable release yet. Checksum files are listed separately from the installable files.

### `GET /downloads`

| Parameter | Type | Description |
|---|---|---|
| `os` | `windows`, `linux` or `macos` | Only files for this operating system |
| `arch` | `x86_64` or `arm64` | Only files for this architecture |

```json
{
  "data": [
    {
      "app": { "slug": "softfern-calc", "name": "Softfern Calc", "icon": "/apps/softfern-calc/icon.svg", "kind": "application" },
      "release": { "tag": "v0.1.0", "version": "0.1.0", "...": "..." },
      "assets": [
        {
          "name": "softfern-calc-linux-x86_64.AppImage",
          "label": "AppImage",
          "os": "linux",
          "architecture": "x86_64",
          "kind": "appimage",
          "size_bytes": 24117248,
          "content_type": "application/octet-stream",
          "download_url": "https://github.com/Softfern/Softfern-Calc/releases/download/v0.1.0/softfern-calc-linux-x86_64.AppImage",
          "sha256": "…",
          "download_count": 0
        }
      ],
      "checksum_files": []
    }
  ]
}
```

The values above illustrate the format; real responses contain the files actually published on GitHub. `release` is `null` and `assets` is empty for an application without a published release. Libraries are distributed through their package registry and have no download files.

### `GET /downloads/{app}`

| Parameter | Type | Description |
|---|---|---|
| `os` | `windows`, `linux` or `macos` | Only files for this operating system |
| `arch` | `x86_64` or `arm64` | Only files for this architecture |
| `version` | string | A tag (`v0.1.0`) or version (`0.1.0`) instead of the latest release |

Returns the same entry as `/downloads` for one application, plus `other_releases`: summaries of the application's other releases.

### Assets

| Field | Description |
|---|---|
| `name` | File name on GitHub |
| `label` | Human-readable package type, e.g. `Installer`, `Portable ZIP` or `App bundle (ZIP)` |
| `os`, `architecture` | Detected from the file name; `null` when not platform specific |
| `kind` | `installer`, `portable`, `executable`, `appimage`, `archive`, `disk_image`, `package`, `checksum` or `other` |
| `size_bytes` | File size |
| `download_url` | Direct GitHub release download URL |
| `sha256` | SHA-256 checksum in hexadecimal, or `null` if none was published |
| `download_count` | Download count reported by GitHub |

On macOS, Apple silicon is reported as `arm64` (GitHub file names use `aarch64`).

## Releases

### `GET /releases`

| Parameter | Type | Description |
|---|---|---|
| `page`, `per_page` | integer | [Pagination](/docs/api/overview#pagination) |
| `app` | string | Only releases of this application |
| `prerelease` | boolean | Include prereleases (default `true`) |

Returns a paginated list of releases, newest first. Each release contains the summary fields, the full Markdown `body` and its `assets`.

### `GET /releases/{app}`

The same as `/releases?app={app}`, but returns `404` when the application does not exist.

### `GET /releases/{app}/{version}`

`version` is either the tag (`v0.1.0`) or the version (`0.1.0`).

```json
{
  "data": {
    "app_slug": "softfern-notes",
    "app_name": "Softfern Notes",
    "tag": "v0.1.0",
    "version": "0.1.0",
    "title": "Softfern Notes 0.1.0",
    "published_at": "2026-11-20T14:03:11Z",
    "prerelease": false,
    "summary": "First release …",
    "html_url": "https://github.com/Softfern/Softfern-Notes/releases/tag/v0.1.0",
    "body": "## Highlights\n…",
    "assets": []
  }
}
```

The values above illustrate the format. `body` is the release notes in Markdown as written on GitHub; render it with a Markdown sanitiser, as it is user-authored content.

## Documentation

### `GET /docs`

| Parameter | Type | Description |
|---|---|---|
| `category` | string | Only pages in this category, e.g. `api` |

```json
{
  "data": [
    {
      "slug": "api/overview",
      "title": "API overview",
      "description": "The public, read-only Softfern API …",
      "category": "api",
      "order": 1,
      "url": "https://softfern.sumox.net/docs/api/overview"
    }
  ]
}
```

### `GET /docs/categories`

```json
{ "data": [{ "slug": "getting-started", "title": "Getting Started", "order": 1, "page_count": 3 }] }
```

## Site configuration

### `GET /config`

Public configuration used by the website: `name`, `slogan`, `description`, `site_url`, `api_url`, `github` (organization name and URL), `license`, an optional `announcement` (`message` and optional `href`) and `releases_synced_at`.
