import type { Metadata } from "next";

import { absoluteUrl, siteConfig } from "@/lib/site";

/** Builds page metadata with canonical, Open Graph and Twitter fields. */
export function pageMetadata({
  title,
  description,
  path,
  type = "website",
}: {
  title?: string;
  description?: string;
  path: string;
  type?: "website" | "article";
}): Metadata {
  const fullTitle = title ? `${title} · ${siteConfig.name}` : `${siteConfig.name} · ${siteConfig.slogan}`;
  const desc = description ?? siteConfig.description;
  const url = absoluteUrl(path);
  return {
    title: title ?? { absolute: fullTitle },
    description: desc,
    alternates: { canonical: url },
    openGraph: { type, url, title: fullTitle, description: desc, siteName: siteConfig.name, locale: "en" },
    twitter: { card: "summary_large_image", title: fullTitle, description: desc },
  };
}
