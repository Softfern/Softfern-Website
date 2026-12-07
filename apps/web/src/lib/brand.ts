import "server-only";

import { siteConfig } from "@/lib/site";

/**
 * The Softfern logo is the GitHub organization's avatar.
 *
 * It is fetched on the server and cached in the Next.js data cache. A new
 * deployment starts with an empty cache, so every deploy picks up the current
 * avatar; it is also refreshed every `BRAND_REVALIDATE_SECONDS`. If GitHub
 * cannot be reached, the built-in fern icon is served instead.
 */

export const BRAND_REVALIDATE_SECONDS = 3600;

/** Served files and the avatar size requested from GitHub for each. */
export const BRAND_FILES = {
  "logo.png": 64,
  "favicon-32.png": 32,
  "apple-icon.png": 180,
  "icon-192.png": 192,
  "icon-512.png": 460, // the largest size GitHub serves for avatars
} as const;

export type BrandFile = keyof typeof BRAND_FILES;

export function isBrandFile(value: string): value is BrandFile {
  return Object.hasOwn(BRAND_FILES, value);
}

const ALLOWED_TYPES = new Set(["image/png", "image/jpeg", "image/webp", "image/gif"]);
const MAX_BYTES = 2 * 1024 * 1024;

/** The built-in fern icon on the accent tile, used when GitHub is unavailable. */
export const FALLBACK_LOGO_SVG = `<svg width="128" height="128" viewBox="0 0 128 128" fill="none" xmlns="http://www.w3.org/2000/svg">
  <rect x="4" y="4" width="120" height="120" rx="28" fill="#2F7044"/>
  <g transform="translate(28 28) scale(3)" stroke="#F7F9F5" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
    <path d="M18 10C18 10 12 14 12 21"/>
    <path d="M9.34882 11.1825C7.73784 12.3891 5.44323 12.26 3.9785 10.7953C1.55484 8.37164 2.03957 3.03957 2.03957 3.03957C2.03957 3.03957 7.37164 2.55484 9.7953 4.9785C10.7548 5.93803 11.1412 7.25369 10.9543 8.5"/>
    <path d="M14.9638 12.8175C13.644 11.3832 13.6797 9.14983 15.0708 7.75867C17.2252 5.6043 21.9648 6.03517 21.9648 6.03517C21.9648 6.03517 22.3957 10.7748 20.2413 12.9292C19.4877 13.6828 18.487 14.0386 17.5 13.9967"/>
    <path d="M6 7C6 7 12 12 12 21"/>
  </g>
</svg>
`;

/** The avatar URL for a size. `SOFTFERN_LOGO_URL` overrides the source (for tests or forks). */
export function avatarUrl(size: number): string {
  const url = new URL(process.env.SOFTFERN_LOGO_URL || `https://github.com/${siteConfig.github.organization}.png`);
  url.searchParams.set("size", String(size));
  return url.toString();
}

export interface Avatar {
  body: ArrayBuffer;
  contentType: string;
}

/** Fetches the organization avatar, or returns `null` if it is unavailable or not an image. */
export async function fetchAvatar(size: number): Promise<Avatar | null> {
  try {
    const response = await fetch(avatarUrl(size), {
      headers: { Accept: "image/png,image/jpeg,image/webp,image/*;q=0.8" },
      signal: AbortSignal.timeout(8000),
      next: { revalidate: BRAND_REVALIDATE_SECONDS, tags: ["brand"] },
    });
    if (!response.ok) return null;
    const contentType = (response.headers.get("content-type") ?? "").split(";")[0]!.trim().toLowerCase();
    if (!ALLOWED_TYPES.has(contentType)) return null;
    const body = await response.arrayBuffer();
    if (body.byteLength === 0 || body.byteLength > MAX_BYTES) return null;
    return { body, contentType };
  } catch {
    return null;
  }
}

/** The avatar as a data URL for image generation, or the fallback icon. */
export async function logoDataUrl(size: number): Promise<string> {
  const avatar = await fetchAvatar(size);
  if (avatar) return `data:${avatar.contentType};base64,${Buffer.from(avatar.body).toString("base64")}`;
  return `data:image/svg+xml;base64,${Buffer.from(FALLBACK_LOGO_SVG).toString("base64")}`;
}
