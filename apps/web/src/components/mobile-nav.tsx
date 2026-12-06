"use client";

import { AnimatePresence, motion } from "motion/react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { Dialog } from "radix-ui";
import { useState } from "react";

import { GitHubIcon, Icon } from "@/components/icons/icon";
import { Logo } from "@/components/logo";
import { isActivePath } from "@/components/nav-links";
import { Button } from "@/components/ui/button";
import { mainNav, siteConfig } from "@/lib/site";
import { cn } from "@/lib/utils";

/** Mobile navigation drawer. */
export function MobileNav() {
  const [open, setOpen] = useState(false);
  const pathname = usePathname();
  const [lastPathname, setLastPathname] = useState(pathname);
  // Close the drawer after navigation (including via the logo).
  if (pathname !== lastPathname) {
    setLastPathname(pathname);
    setOpen(false);
  }

  return (
    <Dialog.Root open={open} onOpenChange={setOpen}>
      <Dialog.Trigger asChild>
        <Button variant="ghost" size="icon" className="md:hidden" aria-label="Open navigation">
          <Icon name="menu-01" />
        </Button>
      </Dialog.Trigger>
      <AnimatePresence>
        {open && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay asChild forceMount>
              <motion.div
                className="fixed inset-0 z-50 bg-scrim"
                initial={{ opacity: 0 }}
                animate={{ opacity: 1 }}
                exit={{ opacity: 0 }}
                transition={{ duration: 0.18 }}
              />
            </Dialog.Overlay>
            <Dialog.Content asChild forceMount>
              <motion.div
                className="fixed inset-y-0 right-0 z-50 flex w-full max-w-xs flex-col border-l border-border bg-background shadow-elevated"
                initial={{ x: "100%" }}
                animate={{ x: 0 }}
                exit={{ x: "100%" }}
                transition={{ duration: 0.18, ease: [0.2, 0, 0, 1] }}
              >
                <div className="flex h-16 items-center justify-between border-b border-border px-5">
                  <Logo />
                  <Dialog.Title className="sr-only">Navigation</Dialog.Title>
                  <Dialog.Close asChild>
                    <Button variant="ghost" size="icon" aria-label="Close navigation">
                      <Icon name="cancel-01" />
                    </Button>
                  </Dialog.Close>
                </div>
                <Dialog.Description className="sr-only">Site navigation</Dialog.Description>
                <nav aria-label="Mobile" className="flex-1 overflow-y-auto p-3">
                  <ul className="space-y-1">
                    {mainNav.map((item) => {
                      const active = isActivePath(pathname, item.href);
                      return (
                        <li key={item.href}>
                          <Link
                            href={item.href}
                            onClick={() => setOpen(false)}
                            aria-current={active ? "page" : undefined}
                            className={cn(
                              "flex h-11 items-center rounded-md px-3 font-medium",
                              active ? "bg-surface-active text-text" : "text-text-secondary hover:bg-surface-hover hover:text-text",
                            )}
                          >
                            {item.title}
                          </Link>
                        </li>
                      );
                    })}
                    <li>
                      <a
                        href={siteConfig.github.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="flex h-11 items-center gap-2 rounded-md px-3 font-medium text-text-secondary hover:bg-surface-hover hover:text-text"
                      >
                        <GitHubIcon size={16} />
                        GitHub
                        <Icon name="arrow-up-right-01" size="xs" className="text-text-muted" />
                      </a>
                    </li>
                  </ul>
                </nav>
              </motion.div>
            </Dialog.Content>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  );
}
