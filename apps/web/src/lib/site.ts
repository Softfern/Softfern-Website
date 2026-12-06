/**
 * Site-wide constants and public configuration.
 *
 * `NEXT_PUBLIC_*` values are inlined at build time. Server-only settings
 * (such as the internal API URL) live in `lib/api/config.ts`.
 */

function trimSlash(value: string): string {
  return value.replace(/\/+$/, "");
}

export const siteConfig = {
  name: "Softfern",
  slogan: "Simple software for everyone.",
  description: "Open-source applications built with simplicity, performance, and reliability in mind.",
  url: trimSlash(process.env.NEXT_PUBLIC_SITE_URL || "https://softfern.sumox.net"),
  apiUrl: trimSlash(process.env.NEXT_PUBLIC_API_URL || "https://api.softfern.sumox.net"),
  github: {
    organization: "Softfern",
    url: "https://github.com/Softfern",
    website: "https://github.com/Softfern/Softfern-Website",
  },
  license: "MIT",
} as const;

export type NavItem = { title: string; href: string; external?: boolean };

export const mainNav: NavItem[] = [
  { title: "Home", href: "/" },
  { title: "Applications", href: "/apps" },
  { title: "Documentation", href: "/docs" },
  { title: "Downloads", href: "/downloads" },
  { title: "Releases", href: "/releases" },
];

/** Absolute URL on the canonical domain. */
export function absoluteUrl(path = "/"): string {
  return `${siteConfig.url}${path.startsWith("/") ? path : `/${path}`}`;
}
