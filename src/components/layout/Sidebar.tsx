import { NavLink } from "react-router-dom";
import { clsx } from "clsx";
import {
  Eye,
  Zap,
  History,
  Settings,
  LayoutDashboard,
} from "lucide-react";
import { useCaptureStore } from "@/store";
import { StatusIndicator } from "@/components/common/StatusIndicator";

const navItems = [
  { to: "/", icon: LayoutDashboard, label: "Dashboard" },
  { to: "/watch", icon: Eye, label: "Watch Mode" },
  { to: "/automations", icon: Zap, label: "Automations" },
  { to: "/history", icon: History, label: "Run History" },
  { to: "/settings", icon: Settings, label: "Settings" },
];

export function Sidebar() {
  const isCapturing = useCaptureStore((s) => s.isCapturing);

  return (
    <aside className="w-56 h-screen bg-surface-secondary border-r border-border flex flex-col shrink-0">
      <div className="p-5 border-b border-border">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-lg bg-accent/20 flex items-center justify-center">
            <Zap className="w-4 h-4 text-accent" />
          </div>
          <span className="font-semibold text-text-primary tracking-tight">
            RepeatFlow
          </span>
        </div>
      </div>

      <nav className="flex-1 py-3 px-3 space-y-1">
        {navItems.map(({ to, icon: Icon, label }) => (
          <NavLink
            key={to}
            to={to}
            className={({ isActive }) =>
              clsx(
                "flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors",
                isActive
                  ? "bg-accent/10 text-accent"
                  : "text-text-secondary hover:bg-surface-hover hover:text-text-primary"
              )
            }
          >
            <Icon className="w-4 h-4" />
            <span>{label}</span>
            {label === "Watch Mode" && isCapturing && (
              <StatusIndicator status="active" pulse />
            )}
          </NavLink>
        ))}
      </nav>

      <div className="p-4 border-t border-border">
        {isCapturing ? (
          <div className="flex items-center gap-2 text-xs text-success">
            <StatusIndicator status="active" pulse />
            <span>Recording...</span>
          </div>
        ) : (
          <div className="text-xs text-text-muted">Ready</div>
        )}
      </div>
    </aside>
  );
}
