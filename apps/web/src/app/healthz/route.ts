/**
 * Liveness probe for container orchestration. It does not call the API, so a
 * temporarily unavailable API does not restart the website.
 */
export const dynamic = "force-dynamic";

export function GET() {
  return Response.json({ status: "ok" }, { headers: { "Cache-Control": "no-store" } });
}
