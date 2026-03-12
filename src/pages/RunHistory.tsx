import { useEffect } from "react";
import { History } from "lucide-react";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { EmptyState } from "@/components/common/EmptyState";
import { useAutomationStore } from "@/store";

export function RunHistory() {
  const { runHistory, loadRunHistory } = useAutomationStore();

  useEffect(() => {
    loadRunHistory(100);
  }, [loadRunHistory]);

  return (
    <div className="p-8 max-w-4xl">
      <h1 className="text-2xl font-semibold mb-1">Run History</h1>
      <p className="text-sm text-text-secondary mb-8">
        Past automation replay results
      </p>

      {runHistory.length === 0 ? (
        <EmptyState
          icon={<History className="w-12 h-12" />}
          title="No runs yet"
          description="Run an automation to see the results here"
        />
      ) : (
        <div className="bg-surface-secondary border border-border rounded-xl divide-y divide-border">
          {runHistory.map((run) => (
            <div
              key={run.id}
              className="flex items-center justify-between px-5 py-4"
            >
              <div className="min-w-0 flex-1">
                <p className="text-sm font-medium truncate">
                  {run.automationName}
                </p>
                <p className="text-xs text-text-muted mt-0.5">
                  {new Date(run.startedAt).toLocaleString()}
                  {run.completedAt && (
                    <span>
                      {" "}
                      &middot;{" "}
                      {Math.round(
                        (new Date(run.completedAt).getTime() -
                          new Date(run.startedAt).getTime()) /
                          1000
                      )}
                      s
                    </span>
                  )}
                </p>
                {run.errorMessage && (
                  <p className="text-xs text-danger mt-1">
                    Step {(run.failedStep ?? 0) + 1}: {run.errorMessage}
                  </p>
                )}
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
      )}
    </div>
  );
}
