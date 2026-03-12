import { useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { Eye, Zap, History, AlertTriangle } from "lucide-react";
import { Button } from "@/components/common/Button";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { useAutomationStore, useCaptureStore } from "@/store";
import { checkPermissions } from "@/api/system";
import { useState } from "react";
import type { PermissionStatus } from "@/types";

export function Dashboard() {
  const navigate = useNavigate();
  const automations = useAutomationStore((s) => s.automations);
  const runHistory = useAutomationStore((s) => s.runHistory);
  const loadAutomations = useAutomationStore((s) => s.loadAutomations);
  const loadRunHistory = useAutomationStore((s) => s.loadRunHistory);
  const isCapturing = useCaptureStore((s) => s.isCapturing);
  const [permissions, setPermissions] = useState<PermissionStatus | null>(null);

  useEffect(() => {
    loadAutomations();
    loadRunHistory(5);
    checkPermissions().then(setPermissions).catch(() => {});
  }, [loadAutomations, loadRunHistory]);

  const allPermissionsGranted =
    permissions?.accessibility &&
    permissions?.screenRecording &&
    permissions?.inputMonitoring;

  return (
    <div className="p-8 max-w-4xl">
      <h1 className="text-2xl font-semibold mb-1">Dashboard</h1>
      <p className="text-sm text-text-secondary mb-8">
        Overview of your automations and activity
      </p>

      {permissions && !allPermissionsGranted && (
        <div className="bg-warning/10 border border-warning/20 rounded-xl p-4 mb-6 flex items-start gap-3">
          <AlertTriangle className="w-5 h-5 text-warning shrink-0 mt-0.5" />
          <div>
            <p className="text-sm font-medium text-warning">
              Permissions needed
            </p>
            <p className="text-xs text-text-secondary mt-1">
              RepeatFlow needs Accessibility and Screen Recording permissions to
              capture and replay workflows.
            </p>
            <Button
              variant="secondary"
              size="sm"
              className="mt-3"
              onClick={() => navigate("/settings")}
            >
              Grant Permissions
            </Button>
          </div>
        </div>
      )}

      <div className="grid grid-cols-3 gap-4 mb-8">
        <div className="bg-surface-secondary border border-border rounded-xl p-5">
          <div className="flex items-center justify-between mb-3">
            <Zap className="w-5 h-5 text-accent" />
            <span className="text-2xl font-semibold">{automations.length}</span>
          </div>
          <p className="text-sm text-text-secondary">Saved Automations</p>
        </div>

        <div className="bg-surface-secondary border border-border rounded-xl p-5">
          <div className="flex items-center justify-between mb-3">
            <History className="w-5 h-5 text-info" />
            <span className="text-2xl font-semibold">{runHistory.length}</span>
          </div>
          <p className="text-sm text-text-secondary">Recent Runs</p>
        </div>

        <div className="bg-surface-secondary border border-border rounded-xl p-5">
          <div className="flex items-center justify-between mb-3">
            <Eye className="w-5 h-5 text-success" />
            {isCapturing ? (
              <StatusIndicator status="active" pulse label="Active" />
            ) : (
              <span className="text-sm text-text-muted">Inactive</span>
            )}
          </div>
          <p className="text-sm text-text-secondary">Watch Mode</p>
        </div>
      </div>

      <div className="flex gap-3 mb-8">
        <Button onClick={() => navigate("/watch")}>
          <Eye className="w-4 h-4" />
          Start Watching
        </Button>
        <Button variant="secondary" onClick={() => navigate("/automations")}>
          <Zap className="w-4 h-4" />
          View Automations
        </Button>
      </div>

      {runHistory.length > 0 && (
        <div>
          <h2 className="text-lg font-medium mb-4">Recent Runs</h2>
          <div className="bg-surface-secondary border border-border rounded-xl divide-y divide-border">
            {runHistory.map((run) => (
              <div
                key={run.id}
                className="flex items-center justify-between px-5 py-3"
              >
                <div>
                  <p className="text-sm font-medium">{run.automationName}</p>
                  <p className="text-xs text-text-muted">
                    {new Date(run.startedAt).toLocaleString()}
                  </p>
                </div>
                <StatusIndicator
                  status={
                    run.status === "success"
                      ? "success"
                      : run.status === "failed"
                        ? "error"
                        : run.status === "running"
                          ? "active"
                          : "idle"
                  }
                  label={run.status}
                />
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
