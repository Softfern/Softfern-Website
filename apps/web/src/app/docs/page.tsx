import Link from "next/link";

import { Icon, type IconName } from "@/components/icons/icon";
import { getDocsNav } from "@/lib/docs";
import { pageMetadata } from "@/lib/metadata";

export const metadata = pageMetadata({
  title: "Documentation",
  description: "Install and use Softfern applications, build them from source, contribute, and integrate with the Softfern API.",
  path: "/docs",
});

const categoryIcons: Record<string, IconName> = {
  "getting-started": "leaf-01",
  applications: "settings-01",
  development: "terminal",
  api: "code",
};

export default function DocsIndexPage() {
  const categories = getDocsNav();
  return (
    <div className="max-w-4xl">
      <p className="eyebrow">Documentation</p>
      <h1 className="mt-2 text-[2rem] leading-tight font-semibold tracking-tight text-text md:text-[2.5rem]">Softfern documentation</h1>
      <p className="mt-3 max-w-2xl text-[1.0625rem] leading-relaxed text-text-secondary">
        Guides for installing and using Softfern applications, building them from source, contributing, and working with the public
        Softfern API.
      </p>

      <div className="mt-10 grid gap-5 sm:grid-cols-2">
        {categories.map((category) => (
          <section key={category.slug} className="surface-card p-5">
            <h2 className="flex items-center gap-2 font-semibold text-text">
              <Icon name={categoryIcons[category.slug] ?? "book-01"} size="md" className="text-accent" />
              {category.title}
            </h2>
            <ul className="mt-3 space-y-2">
              {category.pages.map((page) => (
                <li key={page.slug}>
                  <Link href={`/docs/${page.slug}`} className="group block">
                    <span className="text-label font-medium text-text group-hover:text-accent">{page.title}</span>
                    {page.description && <span className="block text-caption text-text-muted">{page.description}</span>}
                  </Link>
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}
