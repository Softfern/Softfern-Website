import type { AppStatus, Arch, Asset, Os } from "@softfern/shared";

export const osLabels: Record<Os, string> = { windows: "Windows", linux: "Linux", macos: "macOS" };
export const archLabels: Record<Arch, string> = { x86_64: "x86_64", arm64: "ARM64" };
export const archDescriptions: Record<Arch, string> = {
  x86_64: "Intel / AMD 64-bit",
  arm64: "ARM 64-bit, Apple silicon",
};

export const statusLabels: Record<AppStatus, string> = {
  active: "Active development",
  maintenance: "Maintenance",
  experimental: "Experimental",
  archived: "Archived",
};

/** Formats a byte count using binary units, e.g. `12.4 MB`. */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes < 0) return "Unknown size";
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value >= 100 ? value.toFixed(0) : value.toFixed(1)} ${units[unit]}`;
}

const dateFormatter = new Intl.DateTimeFormat("en", { year: "numeric", month: "long", day: "numeric", timeZone: "UTC" });
const shortDateFormatter = new Intl.DateTimeFormat("en", { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" });

/** Formats an RFC 3339 timestamp as a UTC calendar date. */
export function formatDate(value: string, style: "long" | "short" = "long"): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return (style === "long" ? dateFormatter : shortDateFormatter).format(date);
}

/** Groups a SHA-256 hex digest for readability without altering it. */
export function shortHash(hash: string): string {
  return `${hash.slice(0, 12)}…${hash.slice(-8)}`;
}

const countFormatter = new Intl.NumberFormat("en");

/** Formats a count with thousands separators, e.g. `12,345`. */
export function formatCount(count: number): string {
  return countFormatter.format(count);
}

/** Returns `1 download` / `12,345 downloads`. */
export function formatDownloads(count: number): string {
  return `${formatCount(count)} ${count === 1 ? "download" : "downloads"}`;
}

/**
 * Total downloads of a release, as reported by GitHub. Checksum files are
 * excluded: they are fetched alongside packages, not installed.
 */
export function totalDownloads(assets: readonly Pick<Asset, "kind" | "download_count">[]): number {
  return assets.reduce((sum, asset) => (asset.kind === "checksum" ? sum : sum + Math.max(0, asset.download_count)), 0);
}

/** Returns `1 release` / `2 releases`. */
export function pluralize(count: number, singular: string, plural = `${singular}s`): string {
  return `${count} ${count === 1 ? singular : plural}`;
}
