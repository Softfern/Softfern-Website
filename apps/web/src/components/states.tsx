import type { ReactNode } from "react";

import { Icon, type IconName } from "@/components/icons/icon";
import { cn } from "@/lib/utils";

/** Mirrors softfern-ui `empty_state`: an icon, a title and a short explanation. */
export function EmptyState({
  icon = "information-circle",
  title,
  children,
  action,
  className,
}: {
  icon?: IconName;
  title: string;
  children?: ReactNode;
  action?: ReactNode;
  className?: string;
}) {
  return (
    <div className={cn("surface-panel flex flex-col items-center px-6 py-10 text-center", className)}>
      <span className="grid size-11 place-items-center rounded-full bg-surface text-text-muted ring-1 ring-border">
        <Icon name={icon} size="lg" />
      </span>
      <h3 className="mt-4 font-semibold text-text">{title}</h3>
      {children && <div className="mt-1 max-w-md text-label text-text-secondary">{children}</div>}
      {action && <div className="mt-5">{action}</div>}
    </div>
  );
}

/** Mirrors softfern-ui `error_message`: a calm, explicit failure notice. */
export function ErrorNotice({ title, children, className }: { title: string; children?: ReactNode; className?: string }) {
  return (
    <div role="alert" className={cn("flex gap-3 rounded-lg border border-transparent bg-danger-subtle px-4 py-3", className)}>
      <Icon name="alert-circle" size="md" className="mt-0.5 shrink-0 text-danger" />
      <div>
        <p className="font-medium text-text">{title}</p>
        {children && <div className="mt-0.5 text-label text-text-secondary">{children}</div>}
      </div>
    </div>
  );
}

/** Explains that live data could not be loaded from the API. */
export function ApiUnavailable({ what }: { what: string }) {
  return (
    <ErrorNotice title={`${what} could not be loaded`}>
      The Softfern API is temporarily unreachable. Release information is always available on{" "}
      <a href="https://github.com/Softfern" className="font-medium text-text underline underline-offset-2" target="_blank" rel="noopener noreferrer">
        GitHub
      </a>
      .
    </ErrorNotice>
  );
}
