import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { TableOfContents } from "@/components/docs/table-of-contents";
import { Icon } from "@/components/icons/icon";
import { getAdjacentDocs, getAllDocs, getDoc } from "@/lib/docs";
import { renderMarkdown } from "@/lib/markdown";
import { pageMetadata } from "@/lib/metadata";
import { siteConfig } from "@/lib/site";

type Props = { params: Promise<{ slug: string[] }> };

export const dynamicParams = false;

export function generateStaticParams() {
  return getAllDocs().map((doc) => ({ slug: doc.slug.split("/") }));
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { slug } = await params;
  const doc = getDoc(slug);
  if (!doc) return {};
  return pageMetadata({ title: doc.title, description: doc.description, path: `/docs/${doc.slug}`, type: "article" });
}

export default async function DocPage({ params }: Props) {
  const { slug } = await params;
  const doc = getDoc(slug);
  if (!doc) notFound();

  const { content, toc } = await renderMarkdown(doc.body, { trusted: true });
  const { prev, next } = getAdjacentDocs(doc.slug);
  const editUrl = `${siteConfig.github.website}/edit/main/content/docs/${doc.slug}.md`;

  return (
    <div className="grid gap-10 xl:grid-cols-[1fr_13rem]">
      <article className="min-w-0">
        <nav aria-label="Breadcrumb" className="mb-6 text-label text-text-muted">
          <ol className="flex flex-wrap items-center gap-1.5">
            <li>
              <Link href="/docs" className="hover:text-text">
                Documentation
              </Link>
            </li>
            <li aria-hidden="true">
              <Icon name="chevron-right" size="xs" />
            </li>
            <li>{doc.categoryTitle}</li>
            <li aria-hidden="true">
              <Icon name="chevron-right" size="xs" />
            </li>
            <li aria-current="page" className="text-text-secondary">
              {doc.title}
            </li>
          </ol>
        </nav>

        <header className="mb-8 border-b border-border pb-6">
          <h1 className="text-[2rem] leading-tight font-semibold tracking-tight text-text">{doc.title}</h1>
          {doc.description && <p className="mt-2 text-[1.0625rem] text-text-secondary">{doc.description}</p>}
        </header>

        {toc.length > 0 && (
          <details className="mb-8 rounded-lg border border-border bg-surface xl:hidden">
            <summary className="cursor-pointer px-3 py-2.5 text-label font-medium text-text">On this page</summary>
            <ul className="space-y-1 border-t border-border px-3 py-3">
              {toc.map((item) => (
                <li key={item.id} className={item.depth === 3 ? "pl-4" : undefined}>
                  <a href={`#${item.id}`} className="text-label text-text-secondary hover:text-text">
                    {item.text}
                  </a>
                </li>
              ))}
            </ul>
          </details>
        )}

        <div className="prose">{content}</div>

        <div className="mt-12 flex items-center justify-between border-t border-border pt-4 text-label">
          <a href={editUrl} target="_blank" rel="noopener noreferrer" className="text-text-muted hover:text-text">
            Edit this page on GitHub
          </a>
        </div>

        {(prev || next) && (
          <nav aria-label="Previous and next pages" className="mt-6 grid gap-4 sm:grid-cols-2">
            {prev ? (
              <Link href={`/docs/${prev.slug}`} className="surface-card group p-4 transition-colors hover:border-border-strong">
                <span className="flex items-center gap-1 text-caption text-text-muted">
                  <Icon name="chevron-left" size="xs" />
                  Previous
                </span>
                <span className="mt-1 block font-medium text-text group-hover:text-accent">{prev.title}</span>
              </Link>
            ) : (
              <span className="hidden sm:block" />
            )}
            {next && (
              <Link href={`/docs/${next.slug}`} className="surface-card group p-4 text-right transition-colors hover:border-border-strong">
                <span className="flex items-center justify-end gap-1 text-caption text-text-muted">
                  Next
                  <Icon name="chevron-right" size="xs" />
                </span>
                <span className="mt-1 block font-medium text-text group-hover:text-accent">{next.title}</span>
              </Link>
            )}
          </nav>
        )}
      </article>

      <aside className="hidden xl:block">
        <div className="sticky top-24">
          <TableOfContents items={toc} />
        </div>
      </aside>
    </div>
  );
}
