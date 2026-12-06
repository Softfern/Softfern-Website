import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { notFound } from "next/navigation";

import { AppIcon, PlatformTable, StatusBadge } from "@/components/app-parts";
import { GitHubIcon, Icon } from "@/components/icons/icon";
import { releaseHref } from "@/components/release-item";
import { ApiUnavailable, EmptyState } from "@/components/states";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ApiRequestError, getApp } from "@/lib/api";
import { formatDate } from "@/lib/format";
import { renderMarkdown } from "@/lib/markdown";
import { pageMetadata } from "@/lib/metadata";
import { absoluteUrl } from "@/lib/site";

export const dynamic = "force-dynamic";

type Props = { params: Promise<{ slug: string }> };

async function loadApp(slug: string) {
  try {
    return { app: await getApp(slug) };
  } catch (error) {
    if (error instanceof ApiRequestError && (error.isNotFound || error.status === 400)) notFound();
    if (error instanceof ApiRequestError) return { error };
    throw error;
  }
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { slug } = await params;
  const result = await loadApp(slug);
  if (!result.app) return { title: "Application" };
  return pageMetadata({ title: result.app.name, description: result.app.tagline, path: `/apps/${slug}` });
}

export default async function AppPage({ params }: Props) {
  const { slug } = await params;
  const result = await loadApp(slug);
  if (!result.app) {
    return (
      <div className="container-page py-16">
        <ApiUnavailable what="This application" />
      </div>
    );
  }
  const app = result.app;
  const release = app.latest_release;
  const isLibrary = app.kind === "library";
  const guides = await Promise.all(
    app.installation.map(async (guide) => ({
      ...guide,
      rendered: (await renderMarkdown(guide.instructions, { trusted: true })).content,
    })),
  );

  const jsonLd = {
    "@context": "https://schema.org",
    "@type": isLibrary ? "SoftwareSourceCode" : "SoftwareApplication",
    name: app.name,
    description: app.description,
    url: absoluteUrl(`/apps/${app.slug}`),
    codeRepository: app.repository.url,
    license: `https://spdx.org/licenses/${app.license}.html`,
    ...(isLibrary
      ? { programmingLanguage: "Rust" }
      : {
          applicationCategory: "DesktopApplication",
          operatingSystem: app.platforms.map((p) => ({ windows: "Windows", linux: "Linux", macos: "macOS" })[p.os]).join(", "),
          offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
          ...(release ? { softwareVersion: release.version, datePublished: release.published_at } : {}),
        }),
  };

  return (
    <>
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd).replace(/</g, "\\u003c") }} />

      <div className="border-b border-border bg-background-subtle">
        <div className="container-page py-10 md:py-14">
          <nav aria-label="Breadcrumb" className="mb-6 text-label text-text-muted">
            <ol className="flex items-center gap-1.5">
              <li>
                <Link href="/apps" className="hover:text-text">
                  Applications
                </Link>
              </li>
              <li aria-hidden="true">
                <Icon name="chevron-right" size="xs" />
              </li>
              <li aria-current="page" className="text-text-secondary">
                {app.name}
              </li>
            </ol>
          </nav>
          <div className="flex flex-col gap-6 md:flex-row md:items-start">
            <AppIcon src={app.icon} name={app.name} size={80} />
            <div className="flex-1">
              <div className="flex flex-wrap items-center gap-2">
                <h1 className="text-[2rem] leading-tight font-semibold tracking-tight text-text md:text-[2.5rem]">{app.name}</h1>
                {isLibrary && <Badge tone="info">Library</Badge>}
              </div>
              <p className="mt-2 max-w-2xl text-[1.0625rem] text-text-secondary">{app.tagline}</p>
              <div className="mt-3 flex flex-wrap items-center gap-2 text-label text-text-muted">
                <StatusBadge status={app.status} />
                {release ? (
                  <span>
                    Latest version{" "}
                    <Link href={releaseHref(release)} className="font-medium text-text hover:text-accent">
                      {release.tag}
                    </Link>{" "}
                    · {formatDate(release.published_at)}
                  </span>
                ) : isLibrary && app.packages[0] ? (
                  <span>Published on {app.packages[0].registry}</span>
                ) : (
                  <span>No published release yet</span>
                )}
                <span>· {app.license} License</span>
              </div>
              <div className="mt-6 flex flex-wrap gap-3">
                {!isLibrary && (
                  <Button asChild variant="primary">
                    <Link href={`/downloads?app=${app.slug}`}>
                      <Icon name="download-01" size="sm" />
                      Download
                    </Link>
                  </Button>
                )}
                {app.docs_path && (
                  <Button asChild>
                    <Link href={app.docs_path}>
                      <Icon name="book-01" size="sm" />
                      Documentation
                    </Link>
                  </Button>
                )}
                <Button asChild variant="ghost">
                  <a href={app.repository.url} target="_blank" rel="noopener noreferrer">
                    <GitHubIcon size={16} />
                    Source code
                  </a>
                </Button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="container-page grid gap-12 py-12 lg:grid-cols-[1fr_20rem]">
        <div className="min-w-0 space-y-14">
          <section aria-labelledby="overview">
            <h2 id="overview" className="text-heading font-semibold tracking-tight text-text">
              Overview
            </h2>
            <p className="mt-3 max-w-3xl text-[1.0625rem] leading-relaxed text-text-secondary">{app.description}</p>
          </section>

          {app.features.length > 0 && (
            <section aria-labelledby="features">
              <h2 id="features" className="text-heading font-semibold tracking-tight text-text">
                Features
              </h2>
              <ul className="mt-5 grid gap-x-8 gap-y-3 sm:grid-cols-2">
                {app.features.map((feature) => (
                  <li key={feature} className="flex gap-2.5 text-text-secondary">
                    <Icon name="checkmark-circle-01" size="md" className="mt-0.5 shrink-0 text-accent" />
                    <span>{feature}</span>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {!isLibrary && (
            <section aria-labelledby="screenshots">
              <h2 id="screenshots" className="text-heading font-semibold tracking-tight text-text">
                Screenshots
              </h2>
              {app.screenshots.length === 0 ? (
                <p className="mt-3 text-text-muted">No screenshots have been published for this application yet.</p>
              ) : (
                <div className="mt-5 grid gap-6 sm:grid-cols-2">
                  {app.screenshots.map((shot) => (
                    <figure key={shot.src} className={shot.width < shot.height ? "sm:max-w-xs" : undefined}>
                      <div className="overflow-hidden rounded-lg border border-border bg-surface">
                        <Image
                          src={shot.src}
                          alt={shot.alt}
                          width={shot.width}
                          height={shot.height}
                          sizes="(min-width: 1024px) 420px, (min-width: 640px) 50vw, 100vw"
                          className="h-auto w-full"
                        />
                      </div>
                      {shot.caption && <figcaption className="mt-2 text-caption text-text-muted">{shot.caption}</figcaption>}
                    </figure>
                  ))}
                </div>
              )}
            </section>
          )}

          <section aria-labelledby="installation">
            <h2 id="installation" className="text-heading font-semibold tracking-tight text-text">
              Installation
            </h2>
            {guides.length === 0 ? (
              <p className="mt-3 text-text-muted">Installation instructions are not available yet.</p>
            ) : (
              <div className="mt-5 space-y-8">
                {guides.map((guide) => (
                  <div key={guide.id}>
                    <h3 className="text-title font-semibold text-text">{guide.title}</h3>
                    <div className="prose mt-2">{guide.rendered}</div>
                  </div>
                ))}
              </div>
            )}
          </section>

          {app.packages.length > 0 && (
            <section aria-labelledby="packages">
              <h2 id="packages" className="text-heading font-semibold tracking-tight text-text">
                Packages
              </h2>
              <ul className="mt-5 divide-y divide-border rounded-lg border border-border bg-surface">
                {app.packages.map((pkg) => (
                  <li key={pkg.name} className="flex flex-col gap-2 px-4 py-3 sm:flex-row sm:items-center sm:justify-between">
                    <div>
                      <p className="font-mono text-[0.875rem] text-text">{pkg.name}</p>
                      {pkg.description && <p className="text-label text-text-secondary">{pkg.description}</p>}
                    </div>
                    <div className="flex gap-4 text-label">
                      <a href={pkg.url} target="_blank" rel="noopener noreferrer" className="text-accent hover:underline">
                        {pkg.registry}
                      </a>
                      {pkg.docs_url && (
                        <a href={pkg.docs_url} target="_blank" rel="noopener noreferrer" className="text-accent hover:underline">
                          API docs
                        </a>
                      )}
                    </div>
                  </li>
                ))}
              </ul>
            </section>
          )}
        </div>

        <aside className="space-y-6 lg:sticky lg:top-24 lg:self-start">
          <div className="surface-card p-5">
            <h2 className="font-semibold text-text">Latest release</h2>
            {release ? (
              <div className="mt-3">
                <p className="flex items-center gap-2">
                  <span className="text-title font-semibold text-text">{release.tag}</span>
                  {release.prerelease && <Badge tone="warning">Prerelease</Badge>}
                </p>
                <p className="text-label text-text-muted">{formatDate(release.published_at)}</p>
                {release.summary && <p className="mt-3 text-label text-text-secondary">{release.summary}</p>}
                <div className="mt-4 flex flex-col gap-2">
                  {!isLibrary && (
                    <Button asChild variant="primary" className="w-full">
                      <Link href={`/downloads?app=${app.slug}`}>
                        <Icon name="download-01" size="sm" />
                        Download {release.tag}
                      </Link>
                    </Button>
                  )}
                  <Button asChild className="w-full">
                    <Link href={releaseHref(release)}>Release notes</Link>
                  </Button>
                </div>
              </div>
            ) : (
              <EmptyState icon="tag-01" title="No release yet" className="mt-3 px-4 py-6">
                {isLibrary ? "This library is distributed through crates.io." : "Downloads will be available after the first release."}
              </EmptyState>
            )}
          </div>

          {app.platforms.length > 0 && (
            <div className="surface-card p-5">
              <h2 className="mb-3 font-semibold text-text">{isLibrary ? "Supported platforms" : "Supported operating systems"}</h2>
              <PlatformTable platforms={app.platforms} />
            </div>
          )}

          {app.requirements.length > 0 && (
            <div className="surface-card p-5">
              <h2 className="font-semibold text-text">System requirements</h2>
              <dl className="mt-3 space-y-3 text-label">
                {app.requirements.map((r) => (
                  <div key={r.label}>
                    <dt className="font-medium text-text">{r.label}</dt>
                    <dd className="text-text-secondary">{r.value}</dd>
                  </div>
                ))}
              </dl>
            </div>
          )}

          <div className="surface-card p-5 text-label">
            <h2 className="font-semibold text-text">Links</h2>
            <ul className="mt-3 space-y-2">
              <li>
                <a href={app.repository.url} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-2 text-text-secondary hover:text-text">
                  <GitHubIcon size={14} />
                  {app.repository.owner}/{app.repository.name}
                </a>
              </li>
              <li>
                <a href={`${app.repository.url}/issues`} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-2 text-text-secondary hover:text-text">
                  <Icon name="alert-circle" size="sm" />
                  Report an issue
                </a>
              </li>
              {app.docs_path && (
                <li>
                  <Link href={app.docs_path} className="inline-flex items-center gap-2 text-text-secondary hover:text-text">
                    <Icon name="book-01" size="sm" />
                    Documentation
                  </Link>
                </li>
              )}
            </ul>
          </div>
        </aside>
      </div>
    </>
  );
}
