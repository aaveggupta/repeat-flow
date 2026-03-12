import { clsx } from "clsx";

interface StatusIndicatorProps {
  status: "active" | "success" | "warning" | "error" | "idle";
  label?: string;
  pulse?: boolean;
}

export function StatusIndicator({
  status,
  label,
  pulse = false,
}: StatusIndicatorProps) {
  return (
    <div className="inline-flex items-center gap-2">
      <span className="relative flex h-2.5 w-2.5">
        {pulse && (
          <span
            className={clsx(
              "absolute inline-flex h-full w-full animate-ping rounded-full opacity-75",
              {
                "bg-success": status === "active" || status === "success",
                "bg-warning": status === "warning",
                "bg-danger": status === "error",
                "bg-text-muted": status === "idle",
              }
            )}
          />
        )}
        <span
          className={clsx("relative inline-flex h-2.5 w-2.5 rounded-full", {
            "bg-success": status === "active" || status === "success",
            "bg-warning": status === "warning",
            "bg-danger": status === "error",
            "bg-text-muted": status === "idle",
          })}
        />
      </span>
      {label && <span className="text-sm text-text-secondary">{label}</span>}
    </div>
  );
}
