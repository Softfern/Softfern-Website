import "server-only";

import { isErrorBody, type ErrorCode } from "@softfern/shared";

/**
 * Centralized, server-side client for the Softfern API.
 *
 * Requests go to `API_INTERNAL_URL` (the private Dokploy/Docker hostname of the
 * API service, e.g. `http://softfern-api:8080`) when set, otherwise to the
 * public `NEXT_PUBLIC_API_URL`. Responses are cached in the Next.js data cache
 * and revalidated in the background, so the API is not called on every visit.
 */

const DEFAULT_REVALIDATE = 300;
const TIMEOUT_MS = 8000;

function baseUrl(): string {
  const url = process.env.API_INTERNAL_URL || process.env.NEXT_PUBLIC_API_URL || "https://api.softfern.sumox.net";
  return url.replace(/\/+$/, "");
}

function defaultRevalidate(): number {
  const value = Number(process.env.API_REVALIDATE_SECONDS);
  return Number.isFinite(value) && value >= 0 ? value : DEFAULT_REVALIDATE;
}

/** An error returned by the API or raised while contacting it. */
export class ApiRequestError extends Error {
  readonly status: number;
  readonly code: ErrorCode | "network_error" | "invalid_response";

  constructor(message: string, status: number, code: ApiRequestError["code"]) {
    super(message);
    this.name = "ApiRequestError";
    this.status = status;
    this.code = code;
  }

  get isNotFound(): boolean {
    return this.status === 404;
  }
}

export type QueryValue = string | number | boolean | null | undefined;

export interface RequestOptions {
  query?: Record<string, QueryValue>;
  /** Seconds before cached data is revalidated. */
  revalidate?: number;
  /** Cache tags for on-demand revalidation. */
  tags?: string[];
}

/** Builds an API URL for a path below `/api/v1`. */
export function apiUrl(path: string, query?: Record<string, QueryValue>): string {
  const url = new URL(`${baseUrl()}/api/v1${path.startsWith("/") ? path : `/${path}`}`);
  for (const [key, value] of Object.entries(query ?? {})) {
    if (value !== undefined && value !== null && value !== "") url.searchParams.set(key, String(value));
  }
  return url.toString();
}

/** Performs a GET request and returns the decoded JSON body. */
export async function apiGet<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const url = apiUrl(path, options.query);
  let response: Response;
  try {
    response = await fetch(url, {
      headers: { Accept: "application/json" },
      signal: AbortSignal.timeout(TIMEOUT_MS),
      next: { revalidate: options.revalidate ?? defaultRevalidate(), tags: ["softfern-api", ...(options.tags ?? [])] },
    });
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    console.error(`[api] request to ${path} failed: ${reason}`);
    throw new ApiRequestError("The Softfern API could not be reached.", 503, "network_error");
  }

  let body: unknown;
  try {
    body = await response.json();
  } catch {
    throw new ApiRequestError("The Softfern API returned an invalid response.", response.status, "invalid_response");
  }

  if (!response.ok) {
    if (isErrorBody(body)) {
      throw new ApiRequestError(body.error.message, response.status, body.error.code);
    }
    throw new ApiRequestError(`The Softfern API returned HTTP ${response.status}.`, response.status, "invalid_response");
  }
  return body as T;
}

/** Result type that lets pages render a graceful state instead of crashing. */
export type ApiResult<T> = { ok: true; data: T } | { ok: false; error: ApiRequestError };

/** Wraps an API call so failures become values. */
export async function settle<T>(promise: Promise<T>): Promise<ApiResult<T>> {
  try {
    return { ok: true, data: await promise };
  } catch (error) {
    if (error instanceof ApiRequestError) return { ok: false, error };
    throw error;
  }
}
