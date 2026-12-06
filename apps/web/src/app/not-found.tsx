import Link from "next/link";

import { Icon } from "@/components/icons/icon";
import { Button } from "@/components/ui/button";

export default function NotFound() {
  return (
    <div className="container-page flex flex-col items-center py-24 text-center">
      <span className="grid size-12 place-items-center rounded-full bg-surface text-text-muted ring-1 ring-border">
        <Icon name="search-01" size="lg" />
      </span>
      <p className="mt-6 text-label font-medium text-accent">404</p>
      <h1 className="mt-1 text-heading font-semibold tracking-tight text-text">Page not found</h1>
      <p className="mt-2 max-w-md text-text-secondary">The page you are looking for does not exist or has moved.</p>
      <div className="mt-8 flex flex-wrap justify-center gap-3">
        <Button asChild variant="primary">
          <Link href="/">Go to the homepage</Link>
        </Button>
        <Button asChild>
          <Link href="/docs">Browse documentation</Link>
        </Button>
      </div>
    </div>
  );
}
