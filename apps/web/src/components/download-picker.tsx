"use client";

import { ARCHITECTURES, OPERATING_SYSTEMS, type AppDownloadsDetail, type Arch, type Asset, type Os } from "@softfern/shared";
import Link from "next/link";
import { useEffect, useState } from "react";

import { AssetList } from "@/components/asset-list";
import { CopyButton } from "@/components/copy-button";
import { GitHubIcon, Icon } from "@/components/icons/icon";
import { releaseHref } from "@/components/release-item";
import { Badge } from "@/components/ui/badge";
import { archDescriptions, archLabels, formatBytes, formatDate, formatDownloads, osLabels } from "@/lib/format";
import { cn } from "@/lib/utils";

/** Preference order when several packages exist for one platform. */
const KIND_PRIORITY: Asset["kind"][] = ["installer", "appimage", "disk_image", "package", "portable", "archive", "executable", "other"];

export function recommendedAsset(assets: Asset[]): Asset | undefined {
  return [...assets].sort((a, b) => KIND_PRIORITY.indexOf(a.kind) - KIND_PRIORITY.indexOf(b.kind))[0];
}

function isOs(value: string | undefined): value is Os {
  return OPERATING_SYSTEMS.includes(value as Os);
}
function isArch(value: string | undefined): value is Arch {
  return ARCHITECTURES.includes(value as Arch);
}

/** Best-effort detection of the visitor's OS. Architecture is only trusted where the browser reports it. */
function detectPlatform(): { os?: Os; arch?: Arch } {
  const nav = navigator as Navigator & { userAgentData?: { platform?: string } };
  const source = `${nav.userAgentData?.platform ?? ""} ${navigator.userAgent}`.toLowerCase();
  if (/android|iphone|ipad/.test(source)) return {};
  if (source.includes("win")) return { os: "windows", arch: /arm64|aarch64/.test(source) ? "arm64" : "x86_64" };
  if (source.includes("mac")) return { os: "macos" };
  if (source.includes("linux")) return { os: "linux", arch: /aarch64|arm64/.test(source) ? "arm64" : undefined };
  return {};
}

interface Props {
  entries: AppDownloadsDetail[];
  initialApp?: string;
  initialOs?: string;
  initialArch?: string;
}

export function DownloadPicker({ entries, initialApp, initialOs, initialArch }: Props) {
  const [slug, setSlug] = useState(entries.some((e) => e.app.slug === initialApp) ? initialApp! : entries[0]!.app.slug);
  const [os, setOs] = useState<Os | undefined>(isOs(initialOs) ? initialOs : undefined);
  const [arch, setArch] = useState<Arch | undefined>(isArch(initialArch) ? initialArch : undefined);
  const [detected, setDetected] = useState<Os | undefined>();

  const entry = entries.find((e) => e.app.slug === slug) ?? entries[0]!;
  const availableOs = OPERATING_SYSTEMS.filter((o) => entry.assets.some((a) => a.os === o));
  const activeOs = os && availableOs.includes(os) ? os : availableOs[0];
  const availableArch = ARCHITECTURES.filter((a) => entry.assets.some((x) => x.os === activeOs && x.architecture === a));
  const activeArch = arch && availableArch.includes(arch) ? arch : availableArch[0];

  // Detect the visitor's platform once, unless the URL already chose one.
  useEffect(() => {
    const platform = detectPlatform();
    // eslint-disable-next-line react-hooks/set-state-in-effect -- browser-only detection after hydration.
    setDetected(platform.os);
    if (!isOs(initialOs) && platform.os) setOs(platform.os);
    if (!isArch(initialArch) && platform.arch) setArch(platform.arch);
  }, [initialOs, initialArch]);

  // Keep the URL shareable without triggering a server round trip.
  useEffect(() => {
    const url = new URL(window.location.href);
    url.searchParams.set("app", slug);
    if (activeOs) url.searchParams.set("os", activeOs);
    else url.searchParams.delete("os");
    if (activeArch) url.searchParams.set("arch", activeArch);
    else url.searchParams.delete("arch");
    window.history.replaceState(null, "", url);
  }, [slug, activeOs, activeArch]);

  const platformAssets = entry.assets.filter(
    (a) => a.os === activeOs && (a.architecture === activeArch || a.architecture === null),
  );
  const recommended = recommendedAsset(platformAssets);
  const unclassified = entry.assets.filter((a) => a.os === null);

  return (
    <div className="grid gap-10 lg:grid-cols-[16rem_1fr]">
      {/* Application selector */}
      <div>
        <h2 id="app-selector" className="mb-3 text-label font-semibold text-text">
          Application
        </h2>
        <div role="radiogroup" aria-labelledby="app-selector" className="flex gap-2 overflow-x-auto lg:flex-col">
          {entries.map((e) => {
            const selected = e.app.slug === slug;
            return (
              <button
                key={e.app.slug}
                type="button"
                role="radio"
                aria-checked={selected}
                onClick={() => setSlug(e.app.slug)}
                className={cn(
                  "flex shrink-0 items-center gap-3 rounded-lg border px-3 py-2.5 text-left transition-colors",
                  selected ? "border-accent bg-accent-subtle" : "border-border bg-surface hover:bg-surface-hover",
                )}
              >
                {/* eslint-disable-next-line @next/next/no-img-element -- small catalog SVG icons */}
                <img src={e.app.icon} alt="" width={32} height={32} className="rounded-[22%]" />
                <span>
                  <span className="block font-medium text-text">{e.app.name}</span>
                  <span className="block text-caption text-text-muted">{e.release ? e.release.tag : "No release yet"}</span>
                </span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="min-w-0">
        {!entry.release ? (
          <div className="surface-panel px-6 py-10 text-center">
            <Icon name="information-circle" size="xl" className="mx-auto text-text-muted" />
            <h2 className="mt-3 font-semibold text-text">No release is available for {entry.app.name} yet</h2>
            <p className="mx-auto mt-1 max-w-md text-label text-text-secondary">
              Downloads appear here as soon as a release is published on GitHub. You can build the application from source in the
              meantime.
            </p>
            <Link href={`/apps/${entry.app.slug}#installation`} className="mt-4 inline-block text-label font-medium text-accent hover:underline">
              Build from source
            </Link>
          </div>
        ) : (
          <>
            <div className="flex flex-wrap items-baseline justify-between gap-3">
              <div>
                <h2 className="text-heading font-semibold tracking-tight text-text">
                  {entry.app.name} {entry.release.tag}
                </h2>
                <p className="mt-1 flex flex-wrap items-center gap-2 text-label text-text-muted">
                  Released <time dateTime={entry.release.published_at}>{formatDate(entry.release.published_at)}</time>
                  {entry.release.prerelease && <Badge tone="warning">Prerelease</Badge>}
                </p>
              </div>
              <div className="flex gap-4 text-label">
                <Link href={releaseHref(entry.release)} className="font-medium text-accent hover:underline">
                  Release notes
                </Link>
                <a href={entry.release.html_url} target="_blank" rel="noopener noreferrer" className="inline-flex items-center gap-1.5 text-text-secondary hover:text-text">
                  <GitHubIcon size={14} />
                  View on GitHub
                </a>
              </div>
            </div>

            {availableOs.length === 0 ? (
              <p className="mt-6 text-text-secondary">
                This release has no platform-specific packages. All attached files are listed below.
              </p>
            ) : (
              <div className="mt-8 grid gap-6 sm:grid-cols-2">
                <fieldset>
                  <legend className="mb-2 text-label font-semibold text-text">Platform</legend>
                  <div className="flex flex-wrap gap-2">
                    {OPERATING_SYSTEMS.map((o) => {
                      const available = availableOs.includes(o);
                      return (
                        <label
                          key={o}
                          className={cn(
                            "inline-flex h-9 items-center gap-2 rounded-md border px-3 text-label font-medium transition-colors",
                            !available && "cursor-not-allowed opacity-50",
                            available && activeOs === o ? "border-accent bg-accent-subtle text-text" : "border-border bg-surface text-text-secondary",
                            available && activeOs !== o && "cursor-pointer hover:bg-surface-hover",
                          )}
                        >
                          <input type="radio" name="os" value={o} checked={activeOs === o} disabled={!available} onChange={() => setOs(o)} className="sr-only" />
                          {osLabels[o]}
                          {detected === o && <span className="text-caption font-normal text-text-muted">(this device)</span>}
                        </label>
                      );
                    })}
                  </div>
                </fieldset>
                <fieldset>
                  <legend className="mb-2 text-label font-semibold text-text">Architecture</legend>
                  <div className="flex flex-wrap gap-2">
                    {ARCHITECTURES.map((a) => {
                      const available = availableArch.includes(a);
                      return (
                        <label
                          key={a}
                          title={archDescriptions[a]}
                          className={cn(
                            "inline-flex h-9 items-center rounded-md border px-3 text-label font-medium transition-colors",
                            !available && "cursor-not-allowed opacity-50",
                            available && activeArch === a ? "border-accent bg-accent-subtle text-text" : "border-border bg-surface text-text-secondary",
                            available && activeArch !== a && "cursor-pointer hover:bg-surface-hover",
                          )}
                        >
                          <input type="radio" name="arch" value={a} checked={activeArch === a} disabled={!available} onChange={() => setArch(a)} className="sr-only" />
                          {archLabels[a]}
                        </label>
                      );
                    })}
                  </div>
                  {activeArch && <p className="mt-1.5 text-caption text-text-muted">{archDescriptions[activeArch]}</p>}
                </fieldset>
              </div>
            )}

            {recommended && activeOs && (
              <div className="surface-card mt-8 p-5 md:p-6">
                <div className="flex flex-col gap-5 md:flex-row md:items-center md:justify-between">
                  <div className="min-w-0">
                    <p className="text-label font-medium text-accent">Recommended for {osLabels[activeOs]}{activeArch ? ` · ${archLabels[activeArch]}` : ""}</p>
                    <p className="mt-1 truncate font-mono text-[0.875rem] text-text" title={recommended.name}>
                      {recommended.name}
                    </p>
                    <p className="mt-0.5 text-caption text-text-muted">
                      {recommended.label} · {formatBytes(recommended.size_bytes)} · {formatDownloads(recommended.download_count)}
                    </p>
                  </div>
                  <a
                    href={recommended.download_url}
                    className="inline-flex h-11 shrink-0 items-center justify-center gap-2 rounded-md bg-accent px-6 text-[0.875rem] font-medium text-text-on-accent shadow-[0_1px_4px_var(--shadow)] hover:bg-accent-hover"
                  >
                    <Icon name="download-01" size="sm" />
                    Download
                  </a>
                </div>
                <div className="mt-5 border-t border-border pt-4">
                  {recommended.sha256 ? (
                    <div className="flex items-start gap-2 text-caption">
                      <span className="mt-0.5 shrink-0 font-medium text-text-secondary">SHA-256</span>
                      <code className="min-w-0 flex-1 font-mono break-all text-text-secondary">{recommended.sha256}</code>
                      <CopyButton value={recommended.sha256} label="Copy checksum" className="size-6" />
                    </div>
                  ) : (
                    <p className="text-caption text-text-muted">
                      No checksum is published for this file.
                      {entry.checksum_files.length > 0 && " See the checksum files attached to the release."}
                    </p>
                  )}
                </div>
              </div>
            )}

            {platformAssets.length > 1 && (
              <section className="mt-8">
                <h3 className="mb-3 font-semibold text-text">Other packages for {activeOs && osLabels[activeOs]}</h3>
                <AssetList assets={platformAssets.filter((a) => a !== recommended)} />
              </section>
            )}

            {(availableOs.length === 0 || unclassified.length > 0) && (
              <section className="mt-8">
                <h3 className="mb-3 font-semibold text-text">{availableOs.length === 0 ? "Files" : "Other files"}</h3>
                <AssetList assets={availableOs.length === 0 ? entry.assets : unclassified} />
              </section>
            )}

            {entry.checksum_files.length > 0 && (
              <section className="mt-8">
                <h3 className="font-semibold text-text">Checksum files</h3>
                <p className="mt-1 mb-3 text-label text-text-secondary">
                  Compare a download with its published hash before opening it, for example with{" "}
                  <code className="font-mono text-text">sha256sum</code>, <code className="font-mono text-text">shasum -a 256</code> or{" "}
                  <code className="font-mono text-text">Get-FileHash</code>.
                </p>
                <ul className="flex flex-wrap gap-2">
                  {entry.checksum_files.map((file) => (
                    <li key={file.name}>
                      <a href={file.download_url} className="inline-flex h-8 items-center gap-1.5 rounded-md border border-border bg-surface px-3 font-mono text-caption text-text-secondary hover:bg-surface-hover hover:text-text">
                        <Icon name="file-01" size="xs" />
                        {file.name}
                      </a>
                    </li>
                  ))}
                </ul>
              </section>
            )}
          </>
        )}

        {entry.other_releases.length > 0 && (
          <section className="mt-12 border-t border-border pt-8">
            <h3 className="font-semibold text-text">Older releases</h3>
            <ul className="mt-3 divide-y divide-border">
              {entry.other_releases.map((r) => (
                <li key={r.tag} className="flex items-center justify-between gap-4 py-2.5 text-label">
                  <Link href={releaseHref(r)} className="font-medium text-text hover:text-accent">
                    {r.tag}
                    {r.prerelease && <Badge tone="warning" className="ml-2">Prerelease</Badge>}
                  </Link>
                  <time dateTime={r.published_at} className="text-text-muted">
                    {formatDate(r.published_at, "short")}
                  </time>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
