import type { MetadataRoute } from "next";

import { siteConfig } from "@/lib/site";

export default function manifest(): MetadataRoute.Manifest {
  return {
    name: siteConfig.name,
    short_name: siteConfig.name,
    description: siteConfig.description,
    start_url: "/",
    display: "browser",
    background_color: "#f7f9f5",
    theme_color: "#2f7044",
    icons: [
      { src: "/brand/icon-192.png", sizes: "192x192" },
      { src: "/brand/icon-512.png", sizes: "460x460" },
    ],
  };
}
