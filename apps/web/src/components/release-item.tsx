import type { ReleaseSummary } from "@softfern/shared";
import Link from "next/link";

import { Icon } from "@/components/icons/icon";
import { Badge } from "@/components/ui/badge";
import { formatDate, formatDownloads } from "@/lib/format";

export function releaseHref(release: Pick<ReleaseSummary, "app_slug" | "tag">): string {
  return `/releases/${release.app_slug}/${encodeURIComponent(release.tag)}`;
}

/** A release row for timelines on the homepage and releases page. */
export function ReleaseItem({ release, downloads }: { release: ReleaseSummary; downloads?: number }) {
  return (
    <article className="relative flex flex-col gap-1 py-5 sm:flex-row sm:gap-6">
      <div className="shrink-0 text-label text-text-muted sm:w-36">
        <time dateTime={release.published_at}>{formatDate(release.published_at, "short")}</time>
        {downloads !== undefined && <p className="sm:mt-0.5">{formatDownloads(downloads)}</p>}
      </div>
      <div className="min-w-0 flex-1">
        <div className="flex flex-wrap items-center gap-2">
          <h3 className="font-semibold text-text">
            <Link href={releaseHref(release)} className="hover:text-accent">
              {release.app_name} {release.tag}
            </Link>
          </h3>
          {release.prerelease && <Badge tone="warning">Prerelease</Badge>}
        </div>
        {release.title !== release.tag && <p className="mt-0.5 text-label text-text-secondary">{release.title}</p>}
        {release.summary && <p className="mt-2 text-text-secondary">{release.summary}</p>}
        <Link href={releaseHref(release)} className="mt-2 inline-flex items-center gap-1 text-label font-medium text-accent hover:underline">
          Release notes
          <Icon name="arrow-right-01" size="xs" />
        </Link>
      </div>
    </article>
  );
}
