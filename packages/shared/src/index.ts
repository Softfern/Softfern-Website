/**
 * Typed models for the Softfern API (`/api/v1`).
 *
 * These mirror the Rust types in `services/api/src/models.rs` and the OpenAPI
 * document served at `/api/v1/openapi.json`. Keep both in sync when the API
 * changes.
 */

export type Os = "windows" | "linux" | "macos";
export type Arch = "x86_64" | "arm64";
export type AppKind = "application" | "library";
export type AppStatus = "active" | "maintenance" | "experimental" | "archived";
export type AssetKind =
  | "installer"
  | "portable"
  | "executable"
  | "appimage"
  | "archive"
  | "disk_image"
  | "package"
  | "checksum"
  | "other";

export const OPERATING_SYSTEMS: readonly Os[] = ["windows", "linux", "macos"];
export const ARCHITECTURES: readonly Arch[] = ["x86_64", "arm64"];

export interface Repository {
  owner: string;
  name: string;
  url: string;
}

export interface Platform {
  os: Os;
  architectures: Arch[];
  minimum_version: string | null;
  notes: string | null;
}

export interface Screenshot {
  src: string;
  alt: string;
  width: number;
  height: number;
  caption: string | null;
}

export interface Requirement {
  label: string;
  value: string;
}

export interface InstallGuide {
  id: string;
  title: string;
  /** Markdown. */
  instructions: string;
}

export interface Package {
  registry: string;
  name: string;
  url: string;
  docs_url: string | null;
  description: string | null;
}

export interface ReleaseSummary {
  app_slug: string;
  app_name: string;
  tag: string;
  version: string;
  title: string;
  /** RFC 3339 timestamp. */
  published_at: string;
  prerelease: boolean;
  summary: string;
  html_url: string;
}

export interface Asset {
  name: string;
  label: string;
  os: Os | null;
  architecture: Arch | null;
  kind: AssetKind;
  size_bytes: number;
  content_type: string | null;
  download_url: string;
  sha256: string | null;
  download_count: number;
}

export interface Release extends ReleaseSummary {
  /** GitHub-flavoured Markdown. */
  body: string;
  assets: Asset[];
}

export interface Application {
  slug: string;
  name: string;
  kind: AppKind;
  status: AppStatus;
  tagline: string;
  description: string;
  repository: Repository;
  homepage: string | null;
  license: string;
  icon: string;
  docs_path: string | null;
  features: string[];
  platforms: Platform[];
  screenshots: Screenshot[];
  requirements: Requirement[];
  installation: InstallGuide[];
  packages: Package[];
  latest_release: ReleaseSummary | null;
}

export interface AppRef {
  slug: string;
  name: string;
  icon: string;
  kind: AppKind;
}

export interface AppDownloads {
  app: AppRef;
  release: ReleaseSummary | null;
  assets: Asset[];
  checksum_files: Asset[];
}

export interface AppDownloadsDetail extends AppDownloads {
  other_releases: ReleaseSummary[];
}

export interface DocPage {
  slug: string;
  title: string;
  description: string;
  category: string;
  order: number;
  url: string;
}

export interface DocCategory {
  slug: string;
  title: string;
  order: number;
  page_count: number;
}

export interface Announcement {
  message: string;
  href: string | null;
}

export interface SiteConfig {
  name: string;
  slogan: string;
  description: string;
  site_url: string;
  api_url: string;
  github: { organization: string; url: string };
  license: string;
  announcement: Announcement | null;
  releases_synced_at: string | null;
}

export interface Health {
  status: "ok";
  version: string;
}

export interface Readiness {
  status: "ready" | "not_ready";
  database: "ok" | "unavailable";
  releases_synced_at: string | null;
}

export interface Data<T> {
  data: T;
}

export interface Pagination {
  page: number;
  per_page: number;
  total: number;
  total_pages: number;
}

export interface Paginated<T> {
  data: T[];
  pagination: Pagination;
}

export type ErrorCode =
  | "bad_request"
  | "unauthorized"
  | "not_found"
  | "rate_limited"
  | "service_unavailable"
  | "internal_error";

export interface ErrorBody {
  error: { code: ErrorCode; message: string };
}

export function isErrorBody(value: unknown): value is ErrorBody {
  return (
    typeof value === "object" &&
    value !== null &&
    "error" in value &&
    typeof (value as ErrorBody).error?.code === "string" &&
    typeof (value as ErrorBody).error?.message === "string"
  );
}
