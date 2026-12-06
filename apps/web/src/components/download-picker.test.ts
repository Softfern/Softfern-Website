import type { Asset } from "@softfern/shared";
import { describe, expect, it } from "vitest";

import { recommendedAsset } from "./download-picker";

const asset = (name: string, kind: Asset["kind"]): Asset => ({
  name,
  label: kind,
  os: "windows",
  architecture: "x86_64",
  kind,
  size_bytes: 1,
  content_type: null,
  download_url: `https://github.com/Softfern/Example/releases/download/v1.0.0/${name}`,
  sha256: null,
  download_count: 0,
});

describe("recommendedAsset", () => {
  it("prefers an installer over portable and standalone builds", () => {
    const assets = [asset("app.exe", "executable"), asset("app.zip", "portable"), asset("app-setup.exe", "installer")];
    expect(recommendedAsset(assets)?.name).toBe("app-setup.exe");
  });

  it("prefers an AppImage over a tar archive", () => {
    expect(recommendedAsset([asset("app.tar.gz", "archive"), asset("app.AppImage", "appimage")])?.kind).toBe("appimage");
  });

  it("does not reorder the input", () => {
    const assets = [asset("app.exe", "executable"), asset("app-setup.exe", "installer")];
    recommendedAsset(assets);
    expect(assets[0]!.name).toBe("app.exe");
  });

  it("returns undefined when there are no files", () => {
    expect(recommendedAsset([])).toBeUndefined();
  });
});
