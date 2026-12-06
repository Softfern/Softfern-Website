"use client";

import { useRouter } from "next/navigation";
import { Dialog } from "radix-ui";
import { useCallback, useEffect, useId, useMemo, useRef, useState, useSyncExternalStore, type KeyboardEvent } from "react";

import { Icon, type IconName } from "@/components/icons/icon";
import { search, type SearchCategory, type SearchItem } from "@/lib/search";
import { cn } from "@/lib/utils";

const categoryIcons: Record<SearchCategory, IconName> = {
  apps: "settings-01",
  docs: "book-01",
  downloads: "download-01",
  releases: "tag-01",
};

type LoadState = "idle" | "loading" | "ready" | "error";

/** Other components can open search by dispatching this event on `window`. */
export const OPEN_SEARCH_EVENT = "softfern:open-search";

const noopSubscribe = () => () => {};

let indexPromise: Promise<SearchItem[]> | null = null;

/**
 * Loads the search index once per page session: documentation entries are
 * prebuilt at build time; applications, releases and downloads come from the
 * API through a cached route. A failure of one source does not hide the other.
 */
function loadIndex(): Promise<SearchItem[]> {
  indexPromise ??= Promise.allSettled([
    fetch("/search/docs.json").then((r) => (r.ok ? (r.json() as Promise<SearchItem[]>) : Promise.reject(r.status))),
    fetch("/search/data.json").then((r) => (r.ok ? (r.json() as Promise<SearchItem[]>) : Promise.reject(r.status))),
  ]).then((results) => {
    const items = results.flatMap((r) => (r.status === "fulfilled" ? r.value : []));
    if (results.every((r) => r.status === "rejected")) {
      indexPromise = null;
      throw new Error("Search is unavailable.");
    }
    return items;
  });
  return indexPromise;
}

export function SearchDialog() {
  const router = useRouter();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [items, setItems] = useState<SearchItem[]>([]);
  const [state, setState] = useState<LoadState>("idle");
  const [active, setActive] = useState(0);
  const isMac = useSyncExternalStore(
    noopSubscribe,
    () => /Mac|iPhone|iPad/.test(navigator.platform),
    () => false,
  );
  const listId = useId();
  const listRef = useRef<HTMLUListElement>(null);

  const groups = useMemo(() => (query.trim() ? search(items, query) : []), [items, query]);
  const flat = useMemo(() => groups.flatMap((g) => g.items), [groups]);
  // Index of the first item of each group within `flat`, for keyboard selection.
  const groupOffsets = useMemo(() => {
    const offsets: number[] = [];
    groups.reduce((offset, group) => {
      offsets.push(offset);
      return offset + group.items.length;
    }, 0);
    return offsets;
  }, [groups]);

  const openDialog = useCallback(() => {
    setOpen(true);
    setState((current) => (current === "ready" ? current : "loading"));
    loadIndex()
      .then((index) => {
        setItems(index);
        setState("ready");
      })
      .catch(() => setState("error"));
  }, []);

  useEffect(() => {
    const onKeyDown = (event: globalThis.KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const typing = target?.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target?.tagName ?? "");
      if ((event.key === "k" && (event.metaKey || event.ctrlKey)) || (event.key === "/" && !typing)) {
        event.preventDefault();
        openDialog();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener(OPEN_SEARCH_EVENT, openDialog);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener(OPEN_SEARCH_EVENT, openDialog);
    };
  }, [openDialog]);

  useEffect(() => {
    listRef.current?.querySelector(`[data-index="${active}"]`)?.scrollIntoView({ block: "nearest" });
  }, [active]);

  const go = (item: SearchItem) => {
    setOpen(false);
    setQuery("");
    if (item.href.startsWith("http")) window.open(item.href, "_blank", "noopener,noreferrer");
    else router.push(item.href);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setActive((i) => (flat.length ? (i + 1) % flat.length : 0));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setActive((i) => (flat.length ? (i - 1 + flat.length) % flat.length : 0));
    } else if (event.key === "Home") {
      setActive(0);
    } else if (event.key === "End") {
      setActive(Math.max(flat.length - 1, 0));
    } else if (event.key === "Enter" && flat[active]) {
      event.preventDefault();
      go(flat[active]);
    }
  };

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (next) openDialog();
        else setOpen(false);
      }}
    >
      <Dialog.Trigger asChild>
        <button
          type="button"
          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-surface px-2.5 text-label text-text-muted transition-colors hover:bg-surface-hover hover:text-text-secondary sm:w-56"
          aria-label="Search the website"
        >
          <Icon name="search-01" size="sm" />
          <span className="hidden flex-1 text-left sm:inline">Search…</span>
          <kbd className="hidden rounded-sm border border-border bg-background-subtle px-1.5 font-sans text-caption text-text-muted sm:inline">
            {isMac ? "⌘K" : "Ctrl K"}
          </kbd>
        </button>
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50 bg-scrim data-[state=open]:animate-[fade-in_180ms_ease-out]" />
        <Dialog.Content
          className="fixed top-[12vh] left-1/2 z-50 flex max-h-[70vh] w-[calc(100%-2rem)] max-w-xl -translate-x-1/2 flex-col overflow-hidden rounded-xl border border-border-strong bg-surface-elevated shadow-elevated"
          aria-describedby={undefined}
        >
          <Dialog.Title className="sr-only">Search</Dialog.Title>
          <div className="flex items-center gap-2 border-b border-border px-4">
            <Icon name="search-01" size="md" className="text-text-muted" />
            <input
              autoFocus
              value={query}
              onChange={(e) => {
                setQuery(e.target.value);
                setActive(0);
              }}
              onKeyDown={onKeyDown}
              placeholder="Search applications, documentation, downloads and releases"
              className="h-13 flex-1 bg-transparent text-body text-text outline-none placeholder:text-text-muted"
              role="combobox"
              aria-expanded={flat.length > 0}
              aria-controls={listId}
              aria-activedescendant={flat[active] ? `${listId}-${active}` : undefined}
              aria-autocomplete="list"
              aria-label="Search"
              type="search"
              spellCheck={false}
            />
            <kbd className="rounded-sm border border-border px-1.5 text-caption text-text-muted">Esc</kbd>
          </div>

          <div className="overflow-y-auto overscroll-contain" aria-live="polite">
            {state === "loading" && (
              <p className="flex items-center gap-2 px-4 py-8 text-label text-text-muted">
                <Icon name="loading-03" size="sm" className="animate-spin" />
                Loading search index…
              </p>
            )}
            {state === "error" && (
              <p className="flex items-center gap-2 px-4 py-8 text-label text-danger">
                <Icon name="alert-circle" size="sm" />
                Search is temporarily unavailable. Please try again later.
              </p>
            )}
            {state === "ready" && !query.trim() && (
              <p className="px-4 py-8 text-label text-text-muted">
                Type to search. Use <kbd className="font-sans">↑</kbd> <kbd className="font-sans">↓</kbd> to move and{" "}
                <kbd className="font-sans">Enter</kbd> to open.
              </p>
            )}
            {state === "ready" && query.trim() && flat.length === 0 && (
              <p className="px-4 py-8 text-label text-text-muted">
                No results for “<span className="text-text">{query.trim()}</span>”.
              </p>
            )}
            {flat.length > 0 && (
              <ul id={listId} ref={listRef} role="listbox" aria-label="Search results" className="p-2">
                {groups.map((group, groupIndex) => (
                  <li key={group.category} role="presentation" className="mb-1 last:mb-0">
                    <div className="px-2 pt-2 pb-1 text-caption font-medium text-text-muted" role="presentation">
                      {group.label}
                    </div>
                    <ul role="group" aria-label={group.label}>
                      {group.items.map((item, i) => {
                        const itemIndex = (groupOffsets[groupIndex] ?? 0) + i;
                        const selected = itemIndex === active;
                        return (
                          <li
                            key={item.id}
                            id={`${listId}-${itemIndex}`}
                            data-index={itemIndex}
                            role="option"
                            aria-selected={selected}
                            onMouseMove={() => setActive(itemIndex)}
                            onClick={() => go(item)}
                            className={cn(
                              "flex cursor-pointer items-start gap-3 rounded-md px-2 py-2",
                              selected ? "bg-surface-active" : "hover:bg-surface-hover",
                            )}
                          >
                            <Icon name={categoryIcons[item.category]} size="sm" className="mt-0.5 shrink-0 text-text-muted" />
                            <span className="min-w-0 flex-1">
                              <span className="block truncate text-label font-medium text-text">
                                {item.context && <span className="text-text-muted">{item.context} / </span>}
                                {item.title}
                              </span>
                              {item.description && (
                                <span className="block truncate text-caption text-text-secondary">{item.description}</span>
                              )}
                            </span>
                            {selected && <Icon name="arrow-right-01" size="sm" className="mt-0.5 shrink-0 text-text-muted" />}
                          </li>
                        );
                      })}
                    </ul>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
