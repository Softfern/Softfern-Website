"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

import { Icon } from "@/components/icons/icon";
import { OPEN_SEARCH_EVENT } from "@/components/search-dialog";
import { cn } from "@/lib/utils";

export interface SidebarCategory {
  slug: string;
  title: string;
  pages: { slug: string; title: string }[];
}

function DocsSearchField() {
  return (
    <button
      type="button"
      onClick={() => window.dispatchEvent(new Event(OPEN_SEARCH_EVENT))}
      className="flex h-9 w-full items-center gap-2 rounded-md border border-border bg-surface px-2.5 text-label text-text-muted hover:bg-surface-hover hover:text-text-secondary"
    >
      <Icon name="search-01" size="sm" />
      Search documentation
    </button>
  );
}

function NavTree({ categories, onNavigate }: { categories: SidebarCategory[]; onNavigate?: () => void }) {
  const pathname = usePathname();
  return (
    <div className="space-y-6">
      {categories.map((category) => (
        <div key={category.slug}>
          <h2 className="px-2 text-caption font-semibold tracking-wide text-text-muted uppercase">{category.title}</h2>
          <ul className="mt-2 space-y-0.5">
            {category.pages.map((page) => {
              const href = `/docs/${page.slug}`;
              const active = pathname === href;
              return (
                <li key={page.slug}>
                  <Link
                    href={href}
                    onClick={onNavigate}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "block rounded-md px-2 py-1.5 text-label transition-colors",
                      active ? "bg-accent-subtle font-medium text-accent" : "text-text-secondary hover:bg-surface-hover hover:text-text",
                    )}
                  >
                    {page.title}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </div>
  );
}

/** Left documentation navigation: sticky on desktop, collapsible on mobile. */
export function DocsSidebar({ categories }: { categories: SidebarCategory[] }) {
  return (
    <>
      <div className="lg:hidden">
        <DocsSearchField />
        <details className="group mt-3 rounded-lg border border-border bg-surface">
          <summary className="flex cursor-pointer list-none items-center justify-between px-3 py-2.5 text-label font-medium text-text [&::-webkit-details-marker]:hidden">
            Documentation menu
            <Icon name="chevron-down" size="sm" className="transition-transform group-open:rotate-180" />
          </summary>
          <nav aria-label="Documentation" className="border-t border-border p-3">
            <NavTree categories={categories} />
          </nav>
        </details>
      </div>
      <div className="hidden lg:sticky lg:top-24 lg:block lg:max-h-[calc(100dvh-7rem)] lg:overflow-y-auto lg:pb-8">
        <DocsSearchField />
        <nav aria-label="Documentation" className="mt-6">
          <NavTree categories={categories} />
        </nav>
      </div>
    </>
  );
}
