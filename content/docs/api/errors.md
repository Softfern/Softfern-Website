---
title: Error handling
description: The Softfern API's error format, status codes and how to handle them.
order: 4
---

## Error format

Every error response has the same JSON shape:

```json
{
  "error": {
    "code": "not_found",
    "message": "Application 'softfern-paint' was not found."
  }
}
```

`code` is a stable, machine-readable identifier: use it in your code. `message` is a human-readable explanation that may change; do not parse it. Error responses are never cached (`Cache-Control: no-store`).

## Error codes

| Status | `code` | Meaning |
|---|---|---|
| 400 | `bad_request` | A parameter is invalid, malformed or unknown |
| 401 | `unauthorized` | A valid bearer token is required ([admin endpoint](/docs/api/authentication) only) |
| 404 | `not_found` | The application, release or path does not exist |
| 408 | — | The request took longer than 15 seconds and was cancelled |
| 429 | `rate_limited` | Too many requests; see `Retry-After` |
| 503 | `service_unavailable` | The database is temporarily unavailable |
| 500 | `internal_error` | An unexpected error occurred |

Internal error details are logged on the server and never included in responses.

## Validation

Requests are validated before any data is read:

- Application slugs contain only lowercase letters, digits and hyphens.
- Versions are at most 64 characters, start with a letter or digit, and contain only letters, digits, `.`, `-`, `_` and `+`.
- `per_page` must be between 1 and 100, and `page` at least 1.
- `os` must be `windows`, `linux` or `macos`; `arch` must be `x86_64` or `arm64`.
- Unknown query parameters are rejected.

For example, `GET /releases?per_page=500` returns:

```json
{ "error": { "code": "bad_request", "message": "per_page must be between 1 and 100" } }
```

## Handling errors

- **`429`:** wait for the number of seconds in the `Retry-After` header before retrying.
- **`503` and `500`:** retry with exponential backoff. Check [`/ready`](/docs/api/endpoints#health-and-readiness) to see whether the database is reachable.
- **`404`:** do not retry. An application with no releases is not an error: its `latest_release` is `null` and its download list is empty.
- **`400`:** fix the request; retrying will not help.

## Request IDs

Every response includes an `x-request-id` header. If you report a problem with the API, include this value so the request can be found in the server logs.
