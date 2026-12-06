import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import type { ComponentProps } from "react";

import { cn } from "@/lib/utils";

/**
 * Button styles from softfern-ui `ButtonVariant` and `ControlSize`:
 * Primary (accent fill with a soft shadow), Secondary (bordered surface, the
 * default), Ghost (no persistent background) and Danger. Heights 28/36/44px,
 * horizontal padding 12/16/24px, radius md (8px), label typography.
 */
export const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-md text-label font-medium transition-colors duration-[120ms] ease-softfern disabled:pointer-events-none disabled:opacity-60 select-none",
  {
    variants: {
      variant: {
        primary:
          "bg-accent text-text-on-accent shadow-[0_1px_4px_var(--shadow)] hover:bg-accent-hover active:bg-accent-pressed",
        secondary: "border border-border bg-surface text-text hover:bg-surface-hover active:bg-surface-active",
        ghost: "text-text-secondary hover:bg-surface-hover hover:text-text active:bg-surface-active",
        danger: "bg-danger text-white hover:brightness-90 active:brightness-80",
      },
      size: {
        sm: "h-7 px-3",
        md: "h-9 px-4",
        lg: "h-11 px-6 text-[0.875rem]",
        icon: "size-9",
        "icon-sm": "size-7",
      },
    },
    defaultVariants: { variant: "secondary", size: "md" },
  },
);

export interface ButtonProps extends ComponentProps<"button">, VariantProps<typeof buttonVariants> {
  /** Render the child element (e.g. a link) with button styles. */
  asChild?: boolean;
}

export function Button({ className, variant, size, asChild = false, ...props }: ButtonProps) {
  const Component = asChild ? Slot.Root : "button";
  return <Component className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}
