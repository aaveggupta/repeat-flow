import { useCallback, useEffect, useRef, useState } from "react";
import { Shield, CheckCircle, XCircle, ExternalLink } from "lucide-react";
import { Button } from "@/components/common/Button";
import type { PermissionStatus } from "@/types";
import {
  checkPermissions,
  requestAccessibilityPermission,
  requestScreenRecordingPermission,
  requestInputMonitoringPermission,
} from "@/api/system";

export function Settings() {
  const [permissions, setPermissions] = useState<PermissionStatus | null>(null);
  const refreshTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const refreshPermissions = useCallback(() => {
    checkPermissions().then(setPermissions).catch(() => {});
  }, []);

  useEffect(() => {
    refreshPermissions();
    return () => {
      if (refreshTimerRef.current) clearTimeout(refreshTimerRef.current);
    };
  }, [refreshPermissions]);

  const requestAndRefresh = useCallback(
    async (requestFn: () => Promise<void>) => {
      try {
        await requestFn();
      } catch (e) {
        console.error("Permission request failed:", e);
      }
      // Clear any pending timer before scheduling a new one.
      if (refreshTimerRef.current) clearTimeout(refreshTimerRef.current);
      refreshTimerRef.current = setTimeout(refreshPermissions, 2000);
    },
    [refreshPermissions],
  );

  const permissionItems = permissions
    ? [
        {
          name: "Accessibility",
          description:
            "Required to read UI elements and simulate clicks/typing during replay",
          granted: permissions.accessibility,
          onRequest: () => requestAndRefresh(requestAccessibilityPermission),
        },
        {
          name: "Screen Recording",
          description:
            "Required for visual element matching when accessibility data is unavailable",
          granted: permissions.screenRecording,
          onRequest: () => requestAndRefresh(requestScreenRecordingPermission),
        },
        {
          name: "Input Monitoring",
          description:
            "Required to capture keyboard and mouse events during Watch Mode",
          granted: permissions.inputMonitoring,
          onRequest: () => requestAndRefresh(requestInputMonitoringPermission),
        },
      ]
    : [];

  return (
    <div className="p-8 max-w-3xl">
      <h1 className="text-2xl font-semibold mb-1">Settings</h1>
      <p className="text-sm text-text-secondary mb-8">
        Manage permissions and preferences
      </p>

      {/* Permissions */}
      <div className="mb-10">
        <div className="flex items-center gap-2 mb-4">
          <Shield className="w-5 h-5 text-accent" />
          <h2 className="text-lg font-medium">macOS Permissions</h2>
        </div>
        <p className="text-sm text-text-secondary mb-5">
          RepeatFlow needs these permissions to capture and replay workflows.
          All data stays local on your Mac.
        </p>

        <div className="space-y-3">
          {permissionItems.map((item) => (
            <div
              key={item.name}
              className="bg-surface-secondary border border-border rounded-xl p-5 flex items-center justify-between"
            >
              <div className="flex items-start gap-3">
                {item.granted ? (
                  <CheckCircle className="w-5 h-5 text-success mt-0.5 shrink-0" />
                ) : (
                  <XCircle className="w-5 h-5 text-danger mt-0.5 shrink-0" />
                )}
                <div>
                  <p className="text-sm font-medium">{item.name}</p>
                  <p className="text-xs text-text-muted mt-0.5">
                    {item.description}
                  </p>
                </div>
              </div>
              {!item.granted && (
                <Button size="sm" onClick={item.onRequest}>
                  <ExternalLink className="w-3 h-3" />
                  Grant
                </Button>
              )}
            </div>
          ))}
        </div>

        <Button
          variant="ghost"
          size="sm"
          className="mt-4"
          onClick={refreshPermissions}
        >
          Refresh Permission Status
        </Button>
      </div>

      {/* About */}
      <div>
        <h2 className="text-lg font-medium mb-4">About</h2>
        <div className="bg-surface-secondary border border-border rounded-xl p-5">
          <p className="text-sm font-medium">RepeatFlow v0.1.0</p>
          <p className="text-xs text-text-muted mt-1">
            Turn repeated desktop behavior into safe, reviewable, reusable
            automations.
          </p>
          <p className="text-xs text-text-muted mt-3">
            All captures, automations, and run data are stored locally on your
            Mac. Nothing is sent to external servers.
          </p>
        </div>
      </div>
    </div>
  );
}
