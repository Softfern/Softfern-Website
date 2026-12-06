import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { ApiRequestError, apiGet, apiUrl, settle } from "./client";

const json = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { "Content-Type": "application/json" } });

describe("apiUrl", () => {
  beforeEach(() => {
    vi.stubEnv("API_INTERNAL_URL", "http://softfern-api:8080/");
  });
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("prefers the internal URL and strips trailing slashes", () => {
    expect(apiUrl("/apps")).toBe("http://softfern-api:8080/api/v1/apps");
  });

  it("falls back to the public URL", () => {
    vi.stubEnv("API_INTERNAL_URL", "");
    vi.stubEnv("NEXT_PUBLIC_API_URL", "https://api.example.test");
    expect(apiUrl("apps")).toBe("https://api.example.test/api/v1/apps");
  });

  it("encodes query parameters and skips empty values", () => {
    const url = new URL(apiUrl("/releases", { page: 2, app: "softfern-notes", os: undefined, arch: null, version: "" }));
    expect(url.searchParams.get("page")).toBe("2");
    expect(url.searchParams.get("app")).toBe("softfern-notes");
    expect([...url.searchParams.keys()].sort()).toEqual(["app", "page"]);
  });
});

describe("apiGet", () => {
  beforeEach(() => {
    vi.stubEnv("API_INTERNAL_URL", "http://softfern-api:8080");
    vi.spyOn(console, "error").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("returns the decoded body", async () => {
    const fetchMock = vi.fn().mockResolvedValue(json({ data: [] }));
    vi.stubGlobal("fetch", fetchMock);
    await expect(apiGet("/apps")).resolves.toEqual({ data: [] });
    expect(fetchMock).toHaveBeenCalledWith("http://softfern-api:8080/api/v1/apps", expect.objectContaining({ next: expect.any(Object) }));
  });

  it("maps API errors to ApiRequestError", async () => {
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(json({ error: { code: "not_found", message: "Nope." } }, 404)));
    const error = await apiGet("/apps/missing").catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiRequestError);
    expect(error).toMatchObject({ status: 404, code: "not_found", message: "Nope.", isNotFound: true });
  });

  it("reports network failures without leaking details", async () => {
    vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("connect ECONNREFUSED 10.0.0.5:8080")));
    const error = await apiGet("/apps").catch((e: unknown) => e);
    expect(error).toMatchObject({ status: 503, code: "network_error" });
    expect((error as Error).message).not.toContain("10.0.0.5");
  });

  it("rejects non-JSON responses", async () => {
    vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response("<html>", { status: 502 })));
    await expect(apiGet("/apps")).rejects.toMatchObject({ code: "invalid_response", status: 502 });
  });
});

describe("settle", () => {
  it("turns API errors into values", async () => {
    const result = await settle(Promise.reject(new ApiRequestError("down", 503, "network_error")));
    expect(result.ok).toBe(false);
  });

  it("passes data through", async () => {
    await expect(settle(Promise.resolve(1))).resolves.toEqual({ ok: true, data: 1 });
  });

  it("rethrows unexpected errors", async () => {
    await expect(settle(Promise.reject(new Error("bug")))).rejects.toThrow("bug");
  });
});
