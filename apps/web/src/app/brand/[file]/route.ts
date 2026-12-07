import { BRAND_FILES, BRAND_REVALIDATE_SECONDS, FALLBACK_LOGO_SVG, fetchAvatar, isBrandFile } from "@/lib/brand";

// Served on request so a new deployment always fetches the current GitHub avatar.
export const dynamic = "force-dynamic";

export async function GET(_request: Request, { params }: { params: Promise<{ file: string }> }) {
  const { file } = await params;
  if (!isBrandFile(file)) return new Response("Not found", { status: 404 });

  const avatar = await fetchAvatar(BRAND_FILES[file]);
  if (avatar) {
    return new Response(avatar.body, {
      headers: {
        "Content-Type": avatar.contentType,
        "Cache-Control": `public, max-age=${BRAND_REVALIDATE_SECONDS}, stale-while-revalidate=86400`,
      },
    });
  }
  // Short cache so the real logo appears soon after GitHub is reachable again.
  return new Response(FALLBACK_LOGO_SVG, {
    headers: { "Content-Type": "image/svg+xml", "Cache-Control": "public, max-age=300" },
  });
}
