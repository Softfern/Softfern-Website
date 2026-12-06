import type { MetadataRoute } from "next";

import { getApps, getReleases, settle } from "@/lib/api";
import { getAllDocs } from "@/lib/docs";
import { absoluteUrl } from "@/lib/site";

export const dynamic = "force-dynamic";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const staticRoutes = ["/", "/apps", "/docs", "/downloads", "/releases"].map((path) => ({
    url: absoluteUrl(path),
    changeFrequency: "weekly" as const,
    priority: path === "/" ? 1 : 0.8,
  }));
  const docs = getAllDocs().map((doc) => ({ url: absoluteUrl(`/docs/${doc.slug}`), changeFrequency: "monthly" as const, priority: 0.6 }));

  const [apps, releases] = await Promise.all([settle(getApps()), settle(getReleases(1, 100))]);
  const appRoutes = apps.ok
    ? apps.data.map((app) => ({
        url: absoluteUrl(`/apps/${app.slug}`),
        lastModified: app.latest_release?.published_at,
        changeFrequency: "weekly" as const,
        priority: 0.9,
      }))
    : [];
  const releaseRoutes = releases.ok
    ? releases.data.data.map((r) => ({
        url: absoluteUrl(`/releases/${r.app_slug}/${encodeURIComponent(r.tag)}`),
        lastModified: r.published_at,
        changeFrequency: "yearly" as const,
        priority: 0.5,
      }))
    : [];

  return [...staticRoutes, ...appRoutes, ...docs, ...releaseRoutes];
}
