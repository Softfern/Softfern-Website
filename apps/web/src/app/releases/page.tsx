import type { Release } from "@softfern/shared";
import Link from "next/link";

import { AssetList } from "@/components/asset-list";
import { GitHubIcon, Icon } from "@/components/icons/icon";
import { PageHeader } from "@/components/page-header";
import { releaseHref } from "@/components/release-item";
import { ApiUnavailable, EmptyState } from "@/components/states";
import { Badge } from "@/components/ui/badge";
import { getApps, getReleases, settle } from "@/lib/api";
import { formatDate, formatDownloads, pluralize, totalDownloads } from "@/lib/format";
import { renderMarkdown } from "@/lib/markdown";
import { pageMetadata } from "@/lib/metadata";
import { cn } from "@/lib/utils";

export const dynamic = "force-dynamic";
export const metadata = pageMetadata({
  title: "Releases",
  description: "Release notes, changelogs and files for every Softfern application, synchronised from GitHub Releases.",
  path: "/releases",
});

const PER_PAGE = 10;

type Props = { searchParams: Promise<Record<string, string | string[] | undefined>> };

function pageHref(page: number, app?: string) {
  const params = new URLSearchParams();
  if (app) params.set("app", app);
  if (page > 1) params.set("page", String(page));
  const qs = params.toString();
  return qs ? `/releases?${qs}` : "/releases";
}

async function ReleaseEntry({ release, repoUrl }: { release: Release; repoUrl?: string }) {
  const { content } = await renderMarkdown(release.body || "_No release notes were provided._", {
    trusted: false,
    linkBase: repoUrl ? `${repoUrl}/blob/${release.tag}/` : undefined,
  });
  return (
    <article className="grid gap-4 py-10 md:grid-cols-[12rem_1fr] md:gap-10">
      <div className="text-label">
        <time dateTime={release.published_at} className="font-medium text-text">
          {formatDate(release.published_at)}
        </time>
        <p className="mt-1 text-text-muted">{release.app_name}</p>
        <p className="mt-1 text-text-muted">{formatDownloads(totalDownloads(release.assets))}</p>
      </div>
      <div className="min-w-0">
        <div className="flex flex-wrap items-center gap-2">
          <h2 className="text-title font-semibold tracking-tight text-text">
            <Link href={releaseHref(release)} className="hover:text-accent">
              {release.app_name} {release.tag}
            </Link>
          </h2>
          {release.prerelease && <Badge tone="warning">Prerelease</Badge>}
        </div>
        {release.title !== release.tag && <p className="mt-0.5 text-text-secondary">{release.title}</p>}
        <div className="prose mt-4 max-h-[28rem] overflow-hidden [mask-image:linear-gradient(to_bottom,black_80%,transparent)]">
          {content}
        </div>
        <div className="mt-4 flex flex-wrap gap-x-5 gap-y-2 text-label">
          <Link href={releaseHref(release)} className="inline-flex items-center gap-1 font-medium text-accent hover:underline">
            Full release notes and {pluralize(release.assets.length, "file")}
            <Icon name="arrow-right-01" size="xs" />
          </Link>
          <a href={release.html_url} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
            <GitHubIcon size={14} />
            GitHub release
          </a>
        </div>
        {release.assets.length > 0 && (
          <details className="mt-4 group">
            <summary className="cursor-pointer text-label font-medium text-text-secondary hover:text-text">
              Show files
            </summary>
            <div className="mt-3">
              <AssetList assets={release.assets} />
            </div>
          </details>
        )}
      </div>
    </article>
  );
}

export default async function ReleasesPage({ searchParams }: Props) {
  const params = await searchParams;
  const rawApp = Array.isArray(params.app) ? params.app[0] : params.app;
  const page = Math.max(1, Math.min(10_000, Number.parseInt(String(params.page ?? "1"), 10) || 1));

  const apps = await settle(getApps());
  const app = apps.ok && apps.data.some((a) => a.slug === rawApp) ? rawApp : undefined;
  const releases = await settle(getReleases(page, PER_PAGE, app));
  const repoUrls = new Map(apps.ok ? apps.data.map((a) => [a.slug, a.repository.url]) : []);

  return (
    <>
      <PageHeader
        eyebrow="Releases"
        title="Release notes"
        description="Every Softfern release, with changelogs and files published on GitHub. GitHub Releases is the authoritative source."
      />
      <div className="container-page py-10">
        {apps.ok && apps.data.length > 1 && (
          <nav aria-label="Filter by application" className="mb-4 flex flex-wrap gap-2">
            {[{ slug: undefined, name: "All applications" }, ...apps.data].map((a) => {
              const active = a.slug === app;
              return (
                <Link
                  key={a.slug ?? "all"}
                  href={pageHref(1, a.slug)}
                  aria-current={active ? "page" : undefined}
                  className={cn(
                    "inline-flex h-8 items-center rounded-md border px-3 text-label font-medium transition-colors",
                    active ? "border-accent bg-accent-subtle text-text" : "border-border bg-surface text-text-secondary hover:bg-surface-hover",
                  )}
                >
                  {a.name}
                </Link>
              );
            })}
          </nav>
        )}

        {!releases.ok ? (
          <ApiUnavailable what="Releases" />
        ) : releases.data.data.length === 0 ? (
          <EmptyState icon="tag-01" title="No releases found" className="mt-6">
            {page > 1 ? "There are no releases on this page." : "Releases appear here as soon as they are published on GitHub."}
          </EmptyState>
        ) : (
          <>
            <div className="divide-y divide-border">
              {releases.data.data.map((release) => (
                <ReleaseEntry key={`${release.app_slug}-${release.tag}`} release={release} repoUrl={repoUrls.get(release.app_slug)} />
              ))}
            </div>
            {releases.data.pagination.total_pages > 1 && (
              <nav aria-label="Pagination" className="flex items-center justify-between border-t border-border pt-6 text-label">
                {page > 1 ? (
                  <Link href={pageHref(page - 1, app)} className="inline-flex items-center gap-1 font-medium text-text-secondary hover:text-text">
                    <Icon name="chevron-left" size="sm" />
                    Newer
                  </Link>
                ) : (
                  <span />
                )}
                <span className="text-text-muted">
                  Page {page} of {releases.data.pagination.total_pages}
                </span>
                {page < releases.data.pagination.total_pages ? (
                  <Link href={pageHref(page + 1, app)} className="inline-flex items-center gap-1 font-medium text-text-secondary hover:text-text">
                    Older
                    <Icon name="chevron-right" size="sm" />
                  </Link>
                ) : (
                  <span />
                )}
              </nav>
            )}
          </>
        )}
      </div>
    </>
  );
}
