import { getAllDocs, getDoc, headings, plainText } from "@/lib/docs";
import type { SearchItem } from "@/lib/search";

// Documentation is static content: this index is generated at build time.
export const dynamic = "force-static";

export function GET() {
  const items: SearchItem[] = getAllDocs().map((meta) => {
    const doc = getDoc(meta.slug.split("/"))!;
    return {
      id: `doc:${doc.slug}`,
      category: "docs",
      title: doc.title,
      description: doc.description,
      context: doc.categoryTitle,
      href: `/docs/${doc.slug}`,
      keywords: `${headings(doc.body).join(" ")} ${plainText(doc.body).slice(0, 2000)}`,
    };
  });
  return Response.json(items);
}
