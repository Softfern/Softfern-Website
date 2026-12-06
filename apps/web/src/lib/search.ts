/**
 * Client-side search over a small, prebuilt index.
 *
 * The index (documentation, applications, releases and downloads) is a few
 * kilobytes, so ranking locally is instant and needs no search service.
 */

export type SearchCategory = "docs" | "apps" | "releases" | "downloads";

export interface SearchItem {
  id: string;
  category: SearchCategory;
  title: string;
  description: string;
  href: string;
  /** Extra text that is searched but not displayed. */
  keywords: string;
  /** Optional context shown before the title, e.g. a docs category. */
  context?: string;
}

export const categoryLabels: Record<SearchCategory, string> = {
  apps: "Applications",
  docs: "Documentation",
  downloads: "Downloads",
  releases: "Releases",
};

const CATEGORY_ORDER: SearchCategory[] = ["apps", "docs", "downloads", "releases"];

function normalize(value: string): string {
  return value.toLowerCase().normalize("NFKD").replace(/[̀-ͯ]/g, "");
}

/** Scores an item for a query; 0 means no match. Every term must match. */
export function scoreItem(item: SearchItem, query: string): number {
  const terms = normalize(query).split(/\s+/).filter(Boolean);
  if (terms.length === 0) return 0;
  const title = normalize(item.title);
  const description = normalize(item.description);
  const keywords = normalize(`${item.context ?? ""} ${item.keywords}`);

  let score = 0;
  for (const term of terms) {
    if (title === term) score += 100;
    else if (title.startsWith(term)) score += 60;
    else if (new RegExp(`\\b${term.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}`).test(title)) score += 40;
    else if (title.includes(term)) score += 25;
    else if (description.includes(term)) score += 12;
    else if (keywords.includes(term)) score += 5;
    else return 0;
  }
  return score;
}

export interface SearchGroup {
  category: SearchCategory;
  label: string;
  items: SearchItem[];
}

/** Returns matching items grouped by category, best matches first. */
export function search(items: SearchItem[], query: string, limitPerGroup = 6): SearchGroup[] {
  const scored = items
    .map((item) => ({ item, score: scoreItem(item, query) }))
    .filter((r) => r.score > 0)
    .sort((a, b) => b.score - a.score || a.item.title.localeCompare(b.item.title));

  return CATEGORY_ORDER.map((category) => ({
    category,
    label: categoryLabels[category],
    items: scored.filter((r) => r.item.category === category).slice(0, limitPerGroup).map((r) => r.item),
  })).filter((group) => group.items.length > 0);
}
