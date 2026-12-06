import "server-only";

import { existsSync, readdirSync, readFileSync } from "node:fs";
import path from "node:path";

import matter from "gray-matter";
import { cache } from "react";

/**
 * File-based documentation.
 *
 * Pages live in `content/docs/<category>/<page>.md` at the repository root,
 * with `_category.json` describing each category. Adding a Markdown file adds
 * a page: navigation, search, the sitemap and the API's `/api/v1/docs`
 * metadata are all derived from these files.
 */

export interface DocMeta {
  slug: string;
  title: string;
  description: string;
  category: string;
  order: number;
}

export interface DocCategoryNav {
  slug: string;
  title: string;
  order: number;
  pages: DocMeta[];
}

export interface Doc extends DocMeta {
  body: string;
  categoryTitle: string;
}

function contentDir(): string {
  const candidates = [
    process.env.SOFTFERN_CONTENT_DIR,
    path.join(process.cwd(), "../../content/docs"),
    path.join(process.cwd(), "content/docs"),
  ].filter((p): p is string => Boolean(p));
  const found = candidates.find((p) => existsSync(p));
  if (!found) throw new Error(`Documentation directory not found. Looked in: ${candidates.join(", ")}`);
  return found;
}

const SLUG_PART = /^[a-z0-9][a-z0-9-]*$/;

function loadAll(): { nav: DocCategoryNav[]; docs: Map<string, Doc> } {
  const root = contentDir();
  const nav: DocCategoryNav[] = [];
  const docs = new Map<string, Doc>();

  for (const entry of readdirSync(root, { withFileTypes: true })) {
    if (!entry.isDirectory() || !SLUG_PART.test(entry.name)) continue;
    const dir = path.join(root, entry.name);
    const meta = JSON.parse(readFileSync(path.join(dir, "_category.json"), "utf8")) as { title: string; order: number };
    const category: DocCategoryNav = { slug: entry.name, title: meta.title, order: meta.order, pages: [] };

    for (const file of readdirSync(dir)) {
      if (!file.endsWith(".md")) continue;
      const stem = file.slice(0, -3);
      if (!SLUG_PART.test(stem)) continue;
      const { data, content } = matter(readFileSync(path.join(dir, file), "utf8"));
      if (typeof data.title !== "string" || !data.title) throw new Error(`${entry.name}/${file}: missing title`);
      const doc: Doc = {
        slug: `${entry.name}/${stem}`,
        title: data.title,
        description: typeof data.description === "string" ? data.description : "",
        category: entry.name,
        categoryTitle: meta.title,
        order: typeof data.order === "number" ? data.order : 0,
        body: content,
      };
      docs.set(doc.slug, doc);
      category.pages.push({ slug: doc.slug, title: doc.title, description: doc.description, category: doc.category, order: doc.order });
    }
    category.pages.sort((a, b) => a.order - b.order || a.slug.localeCompare(b.slug));
    nav.push(category);
  }
  nav.sort((a, b) => a.order - b.order || a.slug.localeCompare(b.slug));
  return { nav, docs };
}

const load = cache(loadAll);

/** Categories with their pages, in navigation order. */
export function getDocsNav(): DocCategoryNav[] {
  return load().nav;
}

/** All pages in navigation order. */
export function getAllDocs(): DocMeta[] {
  return getDocsNav().flatMap((c) => c.pages);
}

/** Returns a page by slug parts, or `undefined`. */
export function getDoc(parts: string[]): Doc | undefined {
  if (parts.length !== 2 || !parts.every((p) => SLUG_PART.test(p))) return undefined;
  return load().docs.get(parts.join("/"));
}

/** Previous and next pages in navigation order. */
export function getAdjacentDocs(slug: string): { prev?: DocMeta; next?: DocMeta } {
  const all = getAllDocs();
  const index = all.findIndex((d) => d.slug === slug);
  return { prev: index > 0 ? all[index - 1] : undefined, next: index >= 0 ? all[index + 1] : undefined };
}

/** Plain text for search indexing: Markdown syntax and code blocks removed. */
export function plainText(markdown: string): string {
  return markdown
    .replace(/```[\s\S]*?```/g, " ")
    .replace(/`([^`]*)`/g, "$1")
    .replace(/!\[[^\]]*\]\([^)]*\)/g, " ")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/^#{1,6}\s+/gm, "")
    .replace(/[*_>|#-]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

/** Heading texts for search indexing. */
export function headings(markdown: string): string[] {
  return [...markdown.replace(/```[\s\S]*?```/g, "").matchAll(/^#{2,3}\s+(.+)$/gm)].map((m) => m[1]!.trim());
}
