import { describe, expect, it } from "vitest";

import { formatBytes, formatCount, formatDate, formatDownloads, pluralize, shortHash, totalDownloads } from "./format";

describe("formatBytes", () => {
  it("uses bytes below one kilobyte", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1023)).toBe("1023 B");
  });

  it("uses binary units with one decimal", () => {
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(24 * 1024 * 1024)).toBe("24.0 MB");
  });

  it("drops decimals for large values", () => {
    expect(formatBytes(150 * 1024 * 1024)).toBe("150 MB");
  });

  it("handles invalid input", () => {
    expect(formatBytes(-1)).toBe("Unknown size");
    expect(formatBytes(Number.NaN)).toBe("Unknown size");
  });
});

describe("formatDate", () => {
  it("formats in UTC", () => {
    expect(formatDate("2026-11-20T23:30:00Z")).toBe("November 20, 2026");
    expect(formatDate("2026-11-20T23:30:00Z", "short")).toBe("Nov 20, 2026");
  });

  it("returns invalid input unchanged", () => {
    expect(formatDate("not a date")).toBe("not a date");
  });
});

describe("shortHash", () => {
  it("shortens long hashes", () => {
    const hash = "a".repeat(64);
    expect(shortHash(hash).length).toBeLessThan(hash.length);
  });
});

describe("pluralize", () => {
  it("chooses the right form", () => {
    expect(pluralize(1, "release")).toBe("1 release");
    expect(pluralize(2, "release")).toBe("2 releases");
    expect(pluralize(0, "entry", "entries")).toBe("0 entries");
  });
});

describe("download counts", () => {
  it("formats counts with thousands separators", () => {
    expect(formatCount(0)).toBe("0");
    expect(formatCount(1234567)).toBe("1,234,567");
  });

  it("labels downloads in singular and plural", () => {
    expect(formatDownloads(0)).toBe("0 downloads");
    expect(formatDownloads(1)).toBe("1 download");
    expect(formatDownloads(12345)).toBe("12,345 downloads");
  });

  it("totals package downloads and ignores checksum files", () => {
    expect(
      totalDownloads([
        { kind: "installer", download_count: 120 },
        { kind: "appimage", download_count: 30 },
        { kind: "checksum", download_count: 500 },
      ]),
    ).toBe(150);
    expect(totalDownloads([])).toBe(0);
  });

  it("never lets a bad count lower the total", () => {
    expect(totalDownloads([{ kind: "archive", download_count: -5 }, { kind: "archive", download_count: 7 }])).toBe(7);
  });
});
