import { getApps, getReleases, settle } from "@/lib/api";
import { osLabels } from "@/lib/format";
import type { SearchItem } from "@/lib/search";

// Built per request from cached API data (see lib/api/client.ts).
export const dynamic = "force-dynamic";

export async function GET() {
  const [apps, releases] = await Promise.all([settle(getApps()), settle(getReleases(1, 50))]);
  if (!apps.ok && !releases.ok) {
    return Response.json({ error: "Search data is temporarily unavailable." }, { status: 503 });
  }

  const items: SearchItem[] = [];
  for (const app of apps.ok ? apps.data : []) {
    items.push({
      id: `app:${app.slug}`,
      category: "apps",
      title: app.name,
      description: app.tagline,
      href: `/apps/${app.slug}`,
      keywords: `${app.description} ${app.features.join(" ")} ${app.kind}`,
    });
    if (app.kind === "application") {
      const platforms = app.platforms.map((p) => osLabels[p.os]).join(", ");
      items.push({
        id: `download:${app.slug}`,
        category: "downloads",
        title: `Download ${app.name}`,
        description: app.latest_release ? `${app.latest_release.tag} for ${platforms}` : "No release published yet",
        href: `/downloads?app=${app.slug}`,
        keywords: `${platforms} install installer setup windows linux macos appimage checksum`,
      });
    }
  }
  for (const release of releases.ok ? releases.data.data : []) {
    items.push({
      id: `release:${release.app_slug}:${release.tag}`,
      category: "releases",
      title: `${release.app_name} ${release.tag}`,
      description: release.summary,
      href: `/releases/${release.app_slug}/${encodeURIComponent(release.tag)}`,
      keywords: `${release.version} ${release.title} changelog release notes`,
    });
  }

  return Response.json(items, { headers: { "Cache-Control": "public, max-age=60, stale-while-revalidate=300" } });
}
