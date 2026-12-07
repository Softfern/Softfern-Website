import type { AppStatus, Os, Platform } from "@softfern/shared";
import Image from "next/image";

import { Badge } from "@/components/ui/badge";
import { archLabels, osLabels, statusLabels } from "@/lib/format";
import { cn } from "@/lib/utils";

/**
 * An application icon from the catalog. SVG icons and the proxied GitHub
 * avatar (`/brand/*`, which can fall back to SVG) are served as-is.
 */
export function AppIcon({ src, name, size = 48, className }: { src: string; name: string; size?: number; className?: string }) {
  return (
    <Image
      src={src}
      alt={`${name} icon`}
      width={size}
      height={size}
      unoptimized={src.endsWith(".svg") || src.startsWith("/brand/")}
      className={cn("shrink-0 rounded-[22%]", className)}
    />
  );
}

const statusTones: Record<AppStatus, "success" | "info" | "warning" | "neutral"> = {
  active: "success",
  maintenance: "info",
  experimental: "warning",
  archived: "neutral",
};

export function StatusBadge({ status }: { status: AppStatus }) {
  return <Badge tone={statusTones[status]}>{statusLabels[status]}</Badge>;
}

/** Compact list of supported operating systems. */
export function PlatformBadges({ platforms }: { platforms: Platform[] }) {
  if (platforms.length === 0) return null;
  return (
    <ul className="flex flex-wrap gap-1.5" aria-label="Supported platforms">
      {platforms.map((p) => (
        <li key={p.os}>
          <Badge title={p.architectures.map((a) => archLabels[a]).join(", ")}>{osLabels[p.os]}</Badge>
        </li>
      ))}
    </ul>
  );
}

/** Detailed platform table: OS, architectures, minimum version and notes. */
export function PlatformTable({ platforms }: { platforms: Platform[] }) {
  return (
    <div className="overflow-x-auto">
      <table className="w-full text-left text-label">
        <thead>
          <tr className="border-b border-border-strong text-text">
            <th className="py-2 pr-4 font-semibold">Operating system</th>
            <th className="py-2 pr-4 font-semibold">Architectures</th>
            <th className="py-2 font-semibold">Notes</th>
          </tr>
        </thead>
        <tbody>
          {platforms.map((p) => (
            <tr key={p.os} className="border-b border-border align-top">
              <td className="py-2.5 pr-4 font-medium text-text">
                {osLabels[p.os]}
                {p.minimum_version && <span className="block text-caption font-normal text-text-muted">{p.minimum_version} or newer</span>}
              </td>
              <td className="py-2.5 pr-4 text-text-secondary">{p.architectures.map((a) => archLabels[a]).join(", ")}</td>
              <td className="py-2.5 text-text-secondary">{p.notes ?? "—"}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export const osOrder: Os[] = ["windows", "macos", "linux"];
