"use client";

import { useEffect } from "react";

import { Icon } from "@/components/icons/icon";
import { Button } from "@/components/ui/button";

export default function ErrorPage({ error, reset }: { error: Error & { digest?: string }; reset: () => void }) {
  useEffect(() => {
    console.error(error);
  }, [error]);

  return (
    <div className="container-page flex flex-col items-center py-24 text-center">
      <span className="grid size-12 place-items-center rounded-full bg-danger-subtle text-danger">
        <Icon name="alert-circle" size="lg" />
      </span>
      <h1 className="mt-6 text-heading font-semibold tracking-tight text-text">Something went wrong</h1>
      <p className="mt-2 max-w-md text-text-secondary">
        An unexpected error occurred while loading this page. Please try again.
        {error.digest && <span className="mt-2 block text-caption text-text-muted">Reference: {error.digest}</span>}
      </p>
      <Button variant="primary" className="mt-8" onClick={reset}>
        Try again
      </Button>
    </div>
  );
}
