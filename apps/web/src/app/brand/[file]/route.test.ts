import { afterEach, describe, expect, it, vi } from "vitest";

import { GET } from "./route";

const call = (file: string) => GET(new Request(`http://localhost/brand/${file}`), { params: Promise.resolve({ file }) });

const png = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

describe("GET /brand/[file]", () => {
  it("serves the GitHub avatar at the size for the file", async () => {
    const fetchMock = vi.fn().mockResolvedValue(new Response(png, { headers: { "Content-Type": "image/png" } }));
    vi.stubGlobal("fetch", fetchMock);

    const response = await call("apple-icon.png");
    expect(response.status).toBe(200);
    expect(response.headers.get("content-type")).toBe("image/png");
    expect(response.headers.get("cache-control")).toContain("max-age=3600");
    expect(new Uint8Array(await response.arrayBuffer())).toEqual(png);
    expect(fetchMock).toHaveBeenCalledWith("https://github.com/Softfern.png?size=180", expect.any(Object));
  });

  it("uses SOFTFERN_LOGO_URL when set", async () => {
    vi.stubEnv("SOFTFERN_LOGO_URL", "https://example.test/logo.png");
    const fetchMock = vi.fn().mockResolvedValue(new Response(png, { headers: { "Content-Type": "image/png" } }));
    vi.stubGlobal("fetch", fetchMock);
    await call("logo.png");
    expect(fetchMock).toHaveBeenCalledWith("https://example.test/logo.png?size=64", expect.any(Object));
  });

  it.each([
    ["a network error", () => Promise.reject(new TypeError("fetch failed"))],
    ["an HTTP error", () => Promise.resolve(new Response("nope", { status: 403 }))],
    ["a non-image response", () => Promise.resolve(new Response("<html>", { headers: { "Content-Type": "text/html" } }))],
    ["an empty image", () => Promise.resolve(new Response(new Uint8Array(), { headers: { "Content-Type": "image/png" } }))],
  ])("falls back to the built-in icon on %s", async (_label, impl) => {
    vi.stubGlobal("fetch", vi.fn().mockImplementation(impl));
    const response = await call("logo.png");
    expect(response.status).toBe(200);
    expect(response.headers.get("content-type")).toBe("image/svg+xml");
    expect(response.headers.get("cache-control")).toBe("public, max-age=300");
    expect(await response.text()).toContain("<svg");
  });

  it("returns 404 for unknown files without contacting GitHub", async () => {
    const fetchMock = vi.fn();
    vi.stubGlobal("fetch", fetchMock);
    for (const file of ["other.png", "constructor", "__proto__", "../secret"]) {
      expect((await call(file)).status).toBe(404);
    }
    expect(fetchMock).not.toHaveBeenCalled();
  });
});
