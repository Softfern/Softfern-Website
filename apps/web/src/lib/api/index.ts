import "server-only";

import type {
  AppDownloads,
  AppDownloadsDetail,
  Application,
  Data,
  DocCategory,
  Paginated,
  Release,
  SiteConfig,
} from "@softfern/shared";
import { cache } from "react";

import { apiGet } from "./client";

export { ApiRequestError, settle, type ApiResult } from "./client";

/**
 * Typed functions for every endpoint the website uses. Each maps 1:1 to a
 * documented `/api/v1` endpoint. `cache` deduplicates calls within a render.
 */

export const getApps = cache(async (): Promise<Application[]> => {
  const res = await apiGet<Data<Application[]>>("/apps", { tags: ["apps"] });
  return res.data;
});

export const getApp = cache(async (slug: string): Promise<Application> => {
  const res = await apiGet<Data<Application>>(`/apps/${encodeURIComponent(slug)}`, { tags: ["apps", `app:${slug}`] });
  return res.data;
});

export const getReleases = cache(
  async (page = 1, perPage = 20, app?: string): Promise<Paginated<Release>> =>
    apiGet<Paginated<Release>>("/releases", { query: { page, per_page: perPage, app }, tags: ["releases"] }),
);

export const getRelease = cache(async (app: string, version: string): Promise<Release> => {
  const res = await apiGet<Data<Release>>(`/releases/${encodeURIComponent(app)}/${encodeURIComponent(version)}`, {
    tags: ["releases", `app:${app}`],
  });
  return res.data;
});

export const getDownloads = cache(async (): Promise<AppDownloads[]> => {
  const res = await apiGet<Data<AppDownloads[]>>("/downloads", { tags: ["downloads"] });
  return res.data;
});

export const getAppDownloads = cache(async (app: string, version?: string): Promise<AppDownloadsDetail> => {
  const res = await apiGet<Data<AppDownloadsDetail>>(`/downloads/${encodeURIComponent(app)}`, {
    query: { version },
    tags: ["downloads", `app:${app}`],
  });
  return res.data;
});

export const getDocCategories = cache(async (): Promise<DocCategory[]> => {
  const res = await apiGet<Data<DocCategory[]>>("/docs/categories", { revalidate: 3600 });
  return res.data;
});

export const getSiteConfig = cache(async (): Promise<SiteConfig> => {
  const res = await apiGet<Data<SiteConfig>>("/config", { tags: ["config"] });
  return res.data;
});
