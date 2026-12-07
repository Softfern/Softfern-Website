import { ImageResponse } from "next/og";

import { logoDataUrl } from "@/lib/brand";
import { siteConfig } from "@/lib/site";

export const alt = `${siteConfig.name}: ${siteConfig.slogan}`;
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";
// Regenerated hourly so it follows the GitHub avatar.
export const revalidate = 3600;

// Palette::light() colors from softfern-ui.
export default async function OpenGraphImage() {
  const logo = await logoDataUrl(144);
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          padding: "72px 80px",
          background: "#f7f9f5",
          color: "#17211a",
          fontFamily: "sans-serif",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 20 }}>
          <img src={logo} width={72} height={72} style={{ borderRadius: 18 }} alt="" />
          <span style={{ fontSize: 44, fontWeight: 600 }}>Softfern</span>
        </div>
        <div style={{ display: "flex", flexDirection: "column" }}>
          <span style={{ fontSize: 84, fontWeight: 600, letterSpacing: -2, lineHeight: 1.05 }}>{siteConfig.slogan}</span>
          <span style={{ marginTop: 24, fontSize: 32, color: "#4a5a4e" }}>{siteConfig.description}</span>
        </div>
        <div style={{ display: "flex", fontSize: 26, color: "#748177", borderTop: "2px solid #dce5d9", paddingTop: 28 }}>
          softfern.sumox.net · github.com/Softfern
        </div>
      </div>
    ),
    size,
  );
}
