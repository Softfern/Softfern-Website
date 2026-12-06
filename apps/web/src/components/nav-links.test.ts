import { describe, expect, it } from "vitest";

import { isActivePath } from "./nav-links";

describe("isActivePath", () => {
  it("matches the home page exactly", () => {
    expect(isActivePath("/", "/")).toBe(true);
    expect(isActivePath("/apps", "/")).toBe(false);
  });

  it("matches a section and its children", () => {
    expect(isActivePath("/docs", "/docs")).toBe(true);
    expect(isActivePath("/docs/api/overview", "/docs")).toBe(true);
  });

  it("does not match a different section with the same prefix", () => {
    expect(isActivePath("/downloads-old", "/downloads")).toBe(false);
  });
});
