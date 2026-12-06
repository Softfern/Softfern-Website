import type { AppDownloadsDetail } from "@softfern/shared";
import Link from "next/link";

import { DownloadPicker } from "@/components/download-picker";
import { PageHeader } from "@/components/page-header";
import { ApiUnavailable, EmptyState } from "@/components/states";
import { getAppDownloads, getApps, settle } from "@/lib/api";
import { pageMetadata } from "@/lib/metadata";

export const dynamic = "force-dynamic";
export const metadata = pageMetadata({
  title: "Downloads",
  description: "Download the latest Softfern applications for Windows, Linux and macOS. Official GitHub release files with SHA-256 checksums.",
  path: "/downloads",
});

type Props = { searchParams: Promise<Record<string, string | string[] | undefined>> };

const first = (value: string | string[] | undefined) => (Array.isArray(value) ? value[0] : value);

export default async function DownloadsPage({ searchParams }: Props) {
  const params = await searchParams;
  const apps = await settle(getApps());

  const downloadable = apps.ok ? apps.data.filter((a) => a.kind === "application") : [];
  const libraries = apps.ok ? apps.data.filter((a) => a.kind === "library") : [];
  const details = await Promise.all(downloadable.map((app) => settle(getAppDownloads(app.slug))));
  const entries = details.filter((d): d is { ok: true; data: AppDownloadsDetail } => d.ok).map((d) => d.data);
  const failed = details.some((d) => !d.ok);

  return (
    <>
      <PageHeader
        eyebrow="Downloads"
        title="Download Softfern"
        description="Every file is an official release asset hosted on GitHub Releases and built from the tagged source. Verify downloads with the published SHA-256 checksums."
      />
      <div className="container-page py-12">
        {!apps.ok ? (
          <ApiUnavailable what="Downloads" />
        ) : entries.length === 0 ? (
          failed ? (
            <ApiUnavailable what="Downloads" />
          ) : (
            <EmptyState icon="download-01" title="No downloads available yet">
              Applications will be downloadable here once their first release is published.
            </EmptyState>
          )
        ) : (
          <DownloadPicker
            entries={entries}
            initialApp={first(params.app)}
            initialOs={first(params.os)}
            initialArch={first(params.arch)}
          />
        )}

        {libraries.length > 0 && (
          <div className="mt-12 border-t border-border pt-8 text-label text-text-secondary">
            <h2 className="font-semibold text-text">Libraries</h2>
            <ul className="mt-2 space-y-1">
              {libraries.map((lib) => (
                <li key={lib.slug}>
                  <Link href={`/apps/${lib.slug}`} className="font-medium text-text hover:text-accent">
                    {lib.name}
                  </Link>{" "}
                  is distributed through{" "}
                  {lib.packages[0] ? (
                    <a href={lib.packages[0].url} target="_blank" rel="noopener noreferrer" className="text-accent hover:underline">
                      {lib.packages[0].registry}
                    </a>
                  ) : (
                    "its package registry"
                  )}{" "}
                  rather than as a download.
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
    </>
  );
}
