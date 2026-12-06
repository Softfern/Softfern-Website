"use client";

import { DropdownMenu } from "radix-ui";
import { useTheme } from "next-themes";
import { useSyncExternalStore } from "react";

import { Icon, type IconName } from "@/components/icons/icon";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

const options: { value: string; label: string; icon: IconName }[] = [
  { value: "light", label: "Light", icon: "sun-01" },
  { value: "dark", label: "Dark", icon: "moon-01" },
  { value: "system", label: "System", icon: "computer" },
];

const subscribe = () => () => {};

/** Light / dark / system theme switcher. */
export function ThemeToggle() {
  const { theme, resolvedTheme, setTheme } = useTheme();
  // The resolved theme is only known on the client.
  const mounted = useSyncExternalStore(subscribe, () => true, () => false);
  const current = mounted ? (resolvedTheme === "dark" ? "moon-01" : "sun-01") : "sun-01";

  return (
    <DropdownMenu.Root>
      <DropdownMenu.Trigger asChild>
        <Button variant="ghost" size="icon" aria-label="Change theme">
          <Icon name={current} size="md" />
        </Button>
      </DropdownMenu.Trigger>
      <DropdownMenu.Portal>
        <DropdownMenu.Content
          align="end"
          sideOffset={6}
          className="z-50 min-w-36 rounded-lg border border-border-strong bg-surface-elevated p-1 shadow-elevated"
        >
          <DropdownMenu.RadioGroup value={mounted ? theme : undefined} onValueChange={setTheme}>
            {options.map((option) => (
              <DropdownMenu.RadioItem
                key={option.value}
                value={option.value}
                className={cn(
                  "flex h-8 cursor-default items-center gap-2 rounded-md px-2 text-label text-text-secondary outline-none select-none",
                  "data-[highlighted]:bg-surface-hover data-[highlighted]:text-text data-[state=checked]:text-text",
                )}
              >
                <Icon name={option.icon} size="sm" />
                <span className="flex-1">{option.label}</span>
                <DropdownMenu.ItemIndicator>
                  <Icon name="checkmark-circle-01" size="sm" className="text-accent" />
                </DropdownMenu.ItemIndicator>
              </DropdownMenu.RadioItem>
            ))}
          </DropdownMenu.RadioGroup>
        </DropdownMenu.Content>
      </DropdownMenu.Portal>
    </DropdownMenu.Root>
  );
}
