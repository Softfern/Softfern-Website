"use client";

import { useState } from "react";

import { Icon } from "@/components/icons/icon";
import { cn } from "@/lib/utils";

/** Copies text to the clipboard, with an announced confirmation. */
export function CopyButton({
  value,
  getValue,
  label = "Copy",
  className,
}: {
  value?: string;
  getValue?: () => string;
  label?: string;
  className?: string;
}) {
  const [copied, setCopied] = useState(false);

  const copy = async () => {
    const text = value ?? getValue?.() ?? "";
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      setCopied(false);
    }
  };

  return (
    <button
      type="button"
      onClick={copy}
      className={cn(
        "inline-flex size-7 items-center justify-center rounded-md text-text-muted transition-colors hover:bg-surface-hover hover:text-text",
        className,
      )}
      aria-label={copied ? "Copied" : label}
      title={copied ? "Copied" : label}
    >
      <Icon name={copied ? "checkmark-circle-01" : "copy-01"} size="sm" className={copied ? "text-success" : undefined} />
      <span className="sr-only" aria-live="polite">
        {copied ? "Copied to clipboard" : ""}
      </span>
    </button>
  );
}
