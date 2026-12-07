import Link from "next/link";

import { cn } from "@/lib/utils";

/** The Softfern wordmark with the organization's GitHub avatar (served by `/brand/logo.png`). */
export function Logo({ className }: { className?: string }) {
  return (
    <Link
      href="/"
      className={cn("inline-flex items-center gap-2 rounded-md text-[1.0625rem] font-semibold tracking-tight text-text", className)}
      aria-label="Softfern home"
    >
      {/* eslint-disable-next-line @next/next/no-img-element -- a tiny proxied avatar; the image optimizer adds nothing here. */}
      <img src="/brand/logo.png" alt="" width={28} height={28} className="size-7 rounded-md" decoding="async" />
      Softfern
    </Link>
  );
}
