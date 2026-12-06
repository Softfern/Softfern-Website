import type { Application } from "@softfern/shared";
import Link from "next/link";

import { AppIcon, PlatformBadges, StatusBadge } from "@/components/app-parts";
import { GitHubIcon, Icon } from "@/components/icons/icon";
import { Badge } from "@/components/ui/badge";
import { formatDate } from "@/lib/format";

/** A catalog entry with version, platforms and links to docs, downloads and source. */
export function AppCard({ app, showFeatures = false }: { app: Application; showFeatures?: boolean }) {
  const release = app.latest_release;
  const isLibrary = app.kind === "library";

  return (
    <article className="surface-card group relative flex flex-col p-5 transition-colors hover:border-border-strong">
      <div className="flex items-start gap-4">
        <AppIcon src={app.icon} name={app.name} size={52} />
        <div className="min-w-0 flex-1">
          <h3 className="text-title font-semibold tracking-tight text-text">
            <Link href={`/apps/${app.slug}`} className="after:absolute after:inset-0 after:rounded-lg focus-visible:outline-none">
              {app.name}
            </Link>
          </h3>
          <div className="mt-1 flex flex-wrap items-center gap-1.5">
            {release ? (
              <Badge tone="accent" title={`Released ${formatDate(release.published_at)}`}>
                v{release.version}
              </Badge>
            ) : isLibrary && app.packages[0] ? (
              <Badge>On {app.packages[0].registry}</Badge>
            ) : (
              <Badge>No release yet</Badge>
            )}
            {isLibrary && <Badge tone="info">Library</Badge>}
            <StatusBadge status={app.status} />
          </div>
        </div>
      </div>

      <p className="mt-4 text-text-secondary">{app.tagline}</p>

      {showFeatures && app.features.length > 0 && (
        <ul className="mt-4 space-y-1.5 text-label text-text-secondary">
          {app.features.slice(0, 4).map((feature) => (
            <li key={feature} className="flex gap-2">
              <Icon name="checkmark-circle-01" size="sm" className="mt-0.5 shrink-0 text-accent" />
              <span>{feature}</span>
            </li>
          ))}
        </ul>
      )}

      <div className="mt-auto pt-5">
        <PlatformBadges platforms={app.platforms} />
        <div className="relative z-10 mt-4 flex flex-wrap gap-x-4 gap-y-2 border-t border-border pt-4 text-label">
          {app.docs_path && (
            <Link href={app.docs_path} className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
              <Icon name="book-01" size="sm" />
              Documentation
            </Link>
          )}
          {isLibrary ? (
            app.packages[0] && (
              <a href={app.packages[0].url} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
                <Icon name="archive" size="sm" />
                crates.io
              </a>
            )
          ) : (
            <Link href={`/downloads?app=${app.slug}`} className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
              <Icon name="download-01" size="sm" />
              Download
            </Link>
          )}
          <a href={app.repository.url} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
            <GitHubIcon size={14} />
            Source
          </a>
        </div>
      </div>
    </article>
  );
}
