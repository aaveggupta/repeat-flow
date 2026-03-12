import { clsx } from "clsx";
import type { ButtonHTMLAttributes, ReactNode } from "react";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "danger" | "ghost";
  size?: "sm" | "md" | "lg";
  children: ReactNode;
  isLoading?: boolean;
}

export function Button({
  variant = "primary",
  size = "md",
  children,
  isLoading,
  disabled,
  className,
  ...props
}: ButtonProps) {
  return (
    <button
      className={clsx(
        "inline-flex items-center justify-center rounded-lg font-medium transition-colors focus:outline-none focus:ring-2 focus:ring-accent/50 disabled:opacity-50 disabled:cursor-not-allowed",
        {
          "bg-accent hover:bg-accent-hover text-white": variant === "primary",
          "bg-surface-elevated hover:bg-surface-hover text-text-primary border border-border":
            variant === "secondary",
          "bg-danger/10 hover:bg-danger/20 text-danger border border-danger/20":
            variant === "danger",
          "hover:bg-surface-hover text-text-secondary": variant === "ghost",
        },
        {
          "px-2.5 py-1.5 text-xs gap-1.5": size === "sm",
          "px-4 py-2 text-sm gap-2": size === "md",
          "px-6 py-3 text-base gap-2.5": size === "lg",
        },
        className
      )}
      disabled={disabled || isLoading}
      {...props}
    >
      {isLoading && (
        <svg
          className="animate-spin h-4 w-4"
          viewBox="0 0 24 24"
          fill="none"
        >
          <circle
            className="opacity-25"
            cx="12"
            cy="12"
            r="10"
            stroke="currentColor"
            strokeWidth="4"
          />
          <path
            className="opacity-75"
            fill="currentColor"
            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"
          />
        </svg>
      )}
      {children}
    </button>
  );
}
