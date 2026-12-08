import type { Asset } from "@softfern/shared";

import { CopyButton } from "@/components/copy-button";
import { Icon } from "@/components/icons/icon";
import { archLabels, formatBytes, formatDownloads, osLabels, shortHash } from "@/lib/format";

/** Release files with size, checksum and official GitHub download links. */
export function AssetList({ assets }: { assets: Asset[] }) {
  if (assets.length === 0) {
    return <p className="text-label text-text-muted">This release has no attached files.</p>;
  }
  return (
    <ul className="divide-y divide-border overflow-hidden rounded-lg border border-border bg-surface">
      {assets.map((asset) => (
        <li key={asset.name} className="flex flex-col gap-2 px-4 py-3 sm:flex-row sm:items-center sm:gap-4">
          <div className="min-w-0 flex-1">
            <p className="truncate font-mono text-[0.8125rem] text-text" title={asset.name}>
              {asset.name}
            </p>
            <p className="mt-0.5 text-caption text-text-muted">
              {[
                asset.label,
                asset.os && osLabels[asset.os],
                asset.architecture && archLabels[asset.architecture],
                formatBytes(asset.size_bytes),
                asset.kind !== "checksum" && formatDownloads(asset.download_count),
              ]
                .filter(Boolean)
                .join(" · ")}
            </p>
            {asset.sha256 && (
              <p className="mt-1 flex items-center gap-1 text-caption text-text-muted">
                <span>SHA-256</span>
                <code className="font-mono text-text-secondary" title={asset.sha256}>
                  {shortHash(asset.sha256)}
                </code>
                <CopyButton value={asset.sha256} label={`Copy SHA-256 of ${asset.name}`} className="size-6" />
              </p>
            )}
          </div>
          <a
            href={asset.download_url}
            className="inline-flex h-8 shrink-0 items-center gap-1.5 self-start rounded-md border border-border bg-surface px-3 text-label font-medium text-text hover:bg-surface-hover sm:self-center"
            rel="noopener noreferrer"
          >
            <Icon name="download-01" size="sm" />
            Download
          </a>
        </li>
      ))}
    </ul>
  );
}
