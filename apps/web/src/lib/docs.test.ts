import { readFileSync } from "node:fs";
import path from "node:path";

import { describe, expect, it } from "vitest";

import { getAdjacentDocs, getAllDocs, getDoc, getDocsNav, headings, plainText } from "./docs";

// Static routes that documentation may link to, besides other documentation pages.
const STATIC_ROUTES = new Set(["/", "/apps", "/docs", "/downloads", "/releases"]);
const catalog = readFileSync(path.resolve(import.meta.dirname, "../../../../services/api/catalog/applications.toml"), "utf8");
const appSlugs = new Set([...catalog.matchAll(/^slug = "([a-z0-9-]+)"$/gm)].map((m) => m[1]!));

describe("documentation content", () => {
  it("has the expected categories in order", () => {
    expect(getDocsNav().map((c) => c.slug)).toEqual(["getting-started", "applications", "development", "api"]);
  });

  it("has a title and description for every page", () => {
    for (const doc of getAllDocs()) {
      expect(doc.title, doc.slug).not.toBe("");
      expect(doc.description, doc.slug).not.toBe("");
    }
  });

  it("contains the pages the site links to", () => {
    for (const slug of ["getting-started/introduction", "getting-started/installation", "development/contributing", "api/overview"]) {
      expect(getDoc(slug.split("/")), slug).toBeDefined();
    }
  });

  it("only links to pages that exist", () => {
    const docs = new Set(getAllDocs().map((d) => `/docs/${d.slug}`));
    for (const meta of getAllDocs()) {
      const doc = getDoc(meta.slug.split("/"))!;
      for (const [, href] of doc.body.matchAll(/\]\((\/[^)\s]*)\)/g)) {
        const pathname = href!.split(/[?#]/)[0]!;
        const appMatch = /^\/apps\/([a-z0-9-]+)$/.exec(pathname);
        const ok = docs.has(pathname) || STATIC_ROUTES.has(pathname) || (appMatch !== null && appSlugs.has(appMatch[1]!));
        expect(ok, `${meta.slug} links to ${href}`).toBe(true);
      }
    }
  });
});

describe("getDoc", () => {
  it("rejects malformed slugs", () => {
    expect(getDoc(["..", "etc"])).toBeUndefined();
    expect(getDoc(["api"])).toBeUndefined();
    expect(getDoc(["api", "overview", "extra"])).toBeUndefined();
  });
});

describe("getAdjacentDocs", () => {
  it("links pages across categories", () => {
    const all = getAllDocs();
    const firstOfSecond = getDocsNav()[1]!.pages[0]!;
    const { prev } = getAdjacentDocs(firstOfSecond.slug);
    expect(prev?.slug).toBe(getDocsNav()[0]!.pages.at(-1)!.slug);
    expect(getAdjacentDocs(all[0]!.slug).prev).toBeUndefined();
    expect(getAdjacentDocs(all.at(-1)!.slug).next).toBeUndefined();
  });
});

describe("plainText and headings", () => {
  const markdown = "## Install\n\nRun `cargo build` and see [the guide](/docs/x).\n\n```bash\nsecret-command\n```\n\n### Verify\n";

  it("strips Markdown syntax and code blocks", () => {
    const text = plainText(markdown);
    expect(text).toContain("cargo build");
    expect(text).toContain("the guide");
    expect(text).not.toContain("secret-command");
    expect(text).not.toContain("](");
  });

  it("extracts second and third level headings", () => {
    expect(headings(markdown)).toEqual(["Install", "Verify"]);
  });
});
