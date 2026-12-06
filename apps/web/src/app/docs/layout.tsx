import type { ReactNode } from "react";

import { DocsSidebar } from "@/components/docs/docs-sidebar";
import { getDocsNav } from "@/lib/docs";

export default function DocsLayout({ children }: { children: ReactNode }) {
  const categories = getDocsNav().map((c) => ({
    slug: c.slug,
    title: c.title,
    pages: c.pages.map((p) => ({ slug: p.slug, title: p.title })),
  }));

  return (
    <div className="container-page grid gap-8 py-8 lg:grid-cols-[15rem_1fr] lg:gap-12 lg:py-12">
      <aside>
        <DocsSidebar categories={categories} />
      </aside>
      <div className="min-w-0">{children}</div>
    </div>
  );
}
