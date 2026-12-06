---
title: Authentication
description: Public endpoints need no authentication; the single administrative endpoint uses a bearer token.
order: 2
---

## Public endpoints

All `GET` endpoints of the Softfern API are public. They need no API key, account or token, and they do not set or read cookies.

## Administrative endpoint

The API has one administrative endpoint, `POST /api/v1/admin/sync`, which schedules an immediate synchronisation of GitHub releases. A release workflow can call it so a new version appears on the website without waiting for the next scheduled sync.

It is protected by a bearer token that the operator configures with the `ADMIN_TOKEN` environment variable. The token must be at least 32 characters long.

```bash
curl -X POST \
  -H "Authorization: Bearer $SOFTFERN_ADMIN_TOKEN" \
  https://api.softfern.sumox.net/api/v1/admin/sync
```

A successful request returns `202 Accepted` and the sync runs in the background:

```json
{ "data": { "status": "scheduled" } }
```

| Situation | Response |
|---|---|
| Missing or invalid token | `401 Unauthorized` with a `WWW-Authenticate: Bearer` header |
| `ADMIN_TOKEN` is not configured | `404 Not Found`; the endpoint is disabled |

The token is compared in constant time and is never logged. Store it as a secret in your CI system; never put it in client-side code or commit it to a repository.

## GitHub credentials

The API may be configured with a GitHub token to raise its GitHub rate limit. That token is used only by the API's background sync, on the server. It is never included in responses, sent to browsers, or sent when downloading checksum files.
