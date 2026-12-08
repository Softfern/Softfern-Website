import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { AppIcon } from "@/components/app-parts";
import { AssetList } from "@/components/asset-list";
import { GitHubIcon, Icon } from "@/components/icons/icon";
import { ApiUnavailable } from "@/components/states";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ApiRequestError, getApp, getRelease } from "@/lib/api";
import { formatCount, formatDate, totalDownloads } from "@/lib/format";
import { renderMarkdown } from "@/lib/markdown";
import { pageMetadata } from "@/lib/metadata";

export const dynamic = "force-dynamic";

type Props = { params: Promise<{ app: string; version: string }> };

async function load(slug: string, version: string) {
  try {
    const [release, app] = await Promise.all([getRelease(slug, decodeURIComponent(version)), getApp(slug)]);
    return { release, app };
  } catch (error) {
    if (error instanceof ApiRequestError && (error.isNotFound || error.status === 400)) notFound();
    if (error instanceof ApiRequestError) return { error };
    throw error;
  }
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { app, version } = await params;
  const result = await load(app, version);
  if (!result.release) return { title: "Release" };
  const r = result.release;
  return pageMetadata({
    title: `${r.app_name} ${r.tag}`,
    description: r.summary || `Release notes and downloads for ${r.app_name} ${r.tag}.`,
    path: `/releases/${app}/${encodeURIComponent(r.tag)}`,
    type: "article",
  });
}

export default async function ReleasePage({ params }: Props) {
  const { app: slug, version } = await params;
  const result = await load(slug, version);
  if (!result.release || !result.app) {
    return (
      <div className="container-page py-16">
        <ApiUnavailable what="This release" />
      </div>
    );
  }
  const { release, app } = result;
  const { content } = await renderMarkdown(release.body || "_No release notes were provided._", {
    trusted: false,
    linkBase: `${app.repository.url}/blob/${release.tag}/`,
  });
  const files = release.assets.filter((a) => a.kind !== "checksum");
  const checksums = release.assets.filter((a) => a.kind === "checksum");

  return (
    <div className="container-page py-10 md:py-14">
      <nav aria-label="Breadcrumb" className="mb-8 text-label text-text-muted">
        <ol className="flex flex-wrap items-center gap-1.5">
          <li>
            <Link href="/releases" className="hover:text-text">
              Releases
            </Link>
          </li>
          <li aria-hidden="true">
            <Icon name="chevron-right" size="xs" />
          </li>
          <li>
            <Link href={`/releases?app=${app.slug}`} className="hover:text-text">
              {app.name}
            </Link>
          </li>
          <li aria-hidden="true">
            <Icon name="chevron-right" size="xs" />
          </li>
          <li aria-current="page" className="text-text-secondary">
            {release.tag}
          </li>
        </ol>
      </nav>

      <div className="grid gap-12 lg:grid-cols-[1fr_18rem]">
        <article className="min-w-0">
          <header className="flex items-start gap-4">
            <AppIcon src={app.icon} name={app.name} size={56} />
            <div>
              <div className="flex flex-wrap items-center gap-2">
                <h1 className="text-[1.75rem] leading-tight font-semibold tracking-tight text-text md:text-[2.25rem]">
                  {app.name} {release.tag}
                </h1>
                {release.prerelease && <Badge tone="warning">Prerelease</Badge>}
              </div>
              <p className="mt-1 text-text-secondary">
                {release.title !== release.tag && <>{release.title} · </>}
                Released <time dateTime={release.published_at}>{formatDate(release.published_at)}</time>
              </p>
            </div>
          </header>

          <section aria-label="Changelog" className="prose mt-10">
            {content}
          </section>

          <section aria-labelledby="files" className="mt-12">
            <h2 id="files" className="mb-4 text-heading font-semibold tracking-tight text-text">
              Files
            </h2>
            <AssetList assets={files} />
            {checksums.length > 0 && (
              <>
                <h3 className="mt-8 mb-3 font-semibold text-text">Checksum files</h3>
                <AssetList assets={checksums} />
              </>
            )}
          </section>
        </article>

        <aside className="space-y-4 lg:sticky lg:top-24 lg:self-start">
          <div className="surface-card p-5">
            <h2 className="font-semibold text-text">This release</h2>
            <dl className="mt-3 space-y-2 text-label">
              <div className="flex justify-between gap-4">
                <dt className="text-text-muted">Version</dt>
                <dd className="font-medium text-text">{release.version}</dd>
              </div>
              <div className="flex justify-between gap-4">
                <dt className="text-text-muted">Published</dt>
                <dd className="text-text">{formatDate(release.published_at, "short")}</dd>
              </div>
              <div className="flex justify-between gap-4">
                <dt className="text-text-muted">Files</dt>
                <dd className="text-text">{files.length}</dd>
              </div>
              <div className="flex justify-between gap-4">
                <dt className="text-text-muted">Downloads</dt>
                <dd className="text-text">{formatCount(totalDownloads(files))}</dd>
              </div>
              <div className="flex justify-between gap-4">
                <dt className="text-text-muted">Channel</dt>
                <dd className="text-text">{release.prerelease ? "Prerelease" : "Stable"}</dd>
              </div>
            </dl>
            <p className="mt-3 text-caption text-text-muted">
              Download counts are reported by GitHub. This website does not track visitors.
            </p>
            <div className="mt-5 flex flex-col gap-2">
              {app.kind === "application" && files.length > 0 && (
                <Button asChild variant="primary" className="w-full">
                  <Link href={`/downloads?app=${app.slug}`}>
                    <Icon name="download-01" size="sm" />
                    Download
                  </Link>
                </Button>
              )}
              <Button asChild className="w-full">
                <a href={release.html_url} target="_blank" rel="noopener noreferrer">
                  <GitHubIcon size={14} />
                  View on GitHub
                </a>
              </Button>
            </div>
          </div>
          <Link href={`/apps/${app.slug}`} className="inline-flex items-center gap-1 text-label font-medium text-accent hover:underline">
            About {app.name}
            <Icon name="arrow-right-01" size="xs" />
          </Link>
        </aside>
      </div>
    </div>
  );
}
