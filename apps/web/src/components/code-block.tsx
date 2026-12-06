"use client";

import { useRef, type ComponentProps } from "react";

import { CopyButton } from "@/components/copy-button";
import { cn } from "@/lib/utils";

/** A highlighted code block (rendered by Shiki on the server) with a copy button. */
export function CodeBlock({ className, children, ...props }: ComponentProps<"pre">) {
  const ref = useRef<HTMLPreElement>(null);
  return (
    <div className="code-block group relative my-5 rounded-lg border border-border bg-background-subtle">
      <pre ref={ref} className={cn(className)} {...props}>
        {children}
      </pre>
      <CopyButton
        getValue={() => ref.current?.innerText.replace(/\n$/, "") ?? ""}
        label="Copy code"
        className="absolute top-2 right-2 bg-background-subtle opacity-100 sm:opacity-0 sm:group-hover:opacity-100 sm:focus-visible:opacity-100"
      />
    </div>
  );
}
