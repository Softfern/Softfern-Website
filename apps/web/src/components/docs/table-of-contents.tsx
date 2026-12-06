"use client";

import { useEffect, useState } from "react";

import { cn } from "@/lib/utils";

export interface TocEntry {
  id: string;
  text: string;
  depth: 2 | 3;
}

/** "On this page" navigation that highlights the section being read. */
export function TableOfContents({ items }: { items: TocEntry[] }) {
  const [activeId, setActiveId] = useState<string | undefined>(items[0]?.id);

  useEffect(() => {
    const headings = items.map((item) => document.getElementById(item.id)).filter((el): el is HTMLElement => el !== null);
    if (headings.length === 0) return;
    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries.filter((e) => e.isIntersecting).sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        if (visible[0]) setActiveId(visible[0].target.id);
      },
      { rootMargin: "-80px 0px -65% 0px" },
    );
    headings.forEach((h) => observer.observe(h));
    return () => observer.disconnect();
  }, [items]);

  if (items.length === 0) return null;

  return (
    <nav aria-label="On this page">
      <h2 className="text-caption font-semibold tracking-wide text-text-muted uppercase">On this page</h2>
      <ul className="mt-3 space-y-1 border-l border-border">
        {items.map((item) => (
          <li key={item.id}>
            <a
              href={`#${item.id}`}
              aria-current={activeId === item.id ? "location" : undefined}
              className={cn(
                "-ml-px block border-l py-1 text-label transition-colors",
                item.depth === 3 ? "pl-6" : "pl-3",
                activeId === item.id ? "border-accent text-text" : "border-transparent text-text-muted hover:text-text-secondary",
              )}
            >
              {item.text}
            </a>
          </li>
        ))}
      </ul>
    </nav>
  );
}
