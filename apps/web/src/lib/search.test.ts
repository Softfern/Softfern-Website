import { describe, expect, it } from "vitest";

import { scoreItem, search, type SearchItem } from "./search";

const item = (overrides: Partial<SearchItem>): SearchItem => ({
  id: overrides.title ?? "id",
  category: "docs",
  title: "Untitled",
  description: "",
  href: "/",
  keywords: "",
  ...overrides,
});

const items: SearchItem[] = [
  item({ id: "notes", category: "apps", title: "Softfern Notes", description: "Offline notes with sticky notes", href: "/apps/softfern-notes" }),
  item({ id: "calc", category: "apps", title: "Softfern Calc", description: "Calculator and unit converter", href: "/apps/softfern-calc" }),
  item({ id: "install", title: "Installation", description: "Download and verify", keywords: "checksum sha256 appimage", href: "/docs/getting-started/installation" }),
  item({ id: "errors", title: "Error handling", description: "API error format", href: "/docs/api/errors" }),
];

describe("scoreItem", () => {
  it("returns 0 for an empty query", () => {
    expect(scoreItem(items[0]!, "   ")).toBe(0);
  });

  it("ranks title matches above description and keyword matches", () => {
    const title = scoreItem(item({ title: "Checksum" }), "checksum");
    const description = scoreItem(item({ description: "verify the checksum" }), "checksum");
    const keyword = scoreItem(item({ keywords: "checksum" }), "checksum");
    expect(title).toBeGreaterThan(description);
    expect(description).toBeGreaterThan(keyword);
    expect(keyword).toBeGreaterThan(0);
  });

  it("requires every term to match", () => {
    expect(scoreItem(items[0]!, "notes calculator")).toBe(0);
    expect(scoreItem(items[0]!, "softfern notes")).toBeGreaterThan(0);
  });

  it("is case and accent insensitive", () => {
    expect(scoreItem(item({ title: "Café" }), "CAFE")).toBeGreaterThan(0);
  });

  it("treats regular expression characters literally", () => {
    expect(() => scoreItem(items[0]!, "(notes")).not.toThrow();
    expect(scoreItem(item({ title: "C++ guide" }), "c++")).toBeGreaterThan(0);
  });
});

describe("search", () => {
  it("groups results by category in a fixed order", () => {
    const groups = search(items, "softfern");
    expect(groups.map((g) => g.category)).toEqual(["apps"]);
    expect(groups[0]!.items.map((i) => i.id).sort()).toEqual(["calc", "notes"]);
  });

  it("finds pages by keywords", () => {
    const groups = search(items, "sha256");
    expect(groups).toHaveLength(1);
    expect(groups[0]!.items[0]!.id).toBe("install");
  });

  it("limits results per group", () => {
    const many = Array.from({ length: 10 }, (_, i) => item({ id: `doc-${i}`, title: `Guide ${i}` }));
    expect(search(many, "guide", 3)[0]!.items).toHaveLength(3);
  });

  it("returns nothing when nothing matches", () => {
    expect(search(items, "spreadsheet")).toEqual([]);
  });
});
