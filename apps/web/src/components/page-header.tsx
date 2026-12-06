import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

export function PageHeader({
  eyebrow,
  title,
  description,
  children,
  className,
}: {
  eyebrow?: string;
  title: string;
  description?: ReactNode;
  children?: ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("border-b border-border bg-background-subtle", className)}>
      <div className="container-page py-12 md:py-16">
        {eyebrow && <p className="eyebrow">{eyebrow}</p>}
        <h1 className="mt-2 text-[2rem] leading-tight font-semibold tracking-tight text-text md:text-[2.5rem]">{title}</h1>
        {description && <p className="mt-3 max-w-2xl text-[1.0625rem] leading-relaxed text-text-secondary">{description}</p>}
        {children && <div className="mt-6">{children}</div>}
      </div>
    </div>
  );
}

export function SectionHeading({ title, description, action }: { title: string; description?: string; action?: ReactNode }) {
  return (
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
      <div>
        <h2 className="text-heading font-semibold tracking-tight text-text">{title}</h2>
        {description && <p className="mt-1 text-text-secondary">{description}</p>}
      </div>
      {action}
    </div>
  );
}
