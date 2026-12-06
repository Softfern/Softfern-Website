import Link from "next/link";

import { Icon } from "@/components/icons/icon";
import { cn } from "@/lib/utils";

/** The Softfern wordmark: the `plant-01` Softfern icon in the fern-green accent. */
export function Logo({ className }: { className?: string }) {
  return (
    <Link
      href="/"
      className={cn("inline-flex items-center gap-2 rounded-md text-[1.0625rem] font-semibold tracking-tight text-text", className)}
      aria-label="Softfern home"
    >
      <span className="grid size-7 place-items-center rounded-md bg-accent text-text-on-accent" aria-hidden="true">
        <Icon name="plant-01" size={18} strokeWidth={1.75} />
      </span>
      Softfern
    </Link>
  );
}
