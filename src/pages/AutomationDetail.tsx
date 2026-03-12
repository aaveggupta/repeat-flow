import { useEffect } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowLeft,
  Play,
  Trash2,
  AlertTriangle,
  Variable,
} from "lucide-react";
import { Button } from "@/components/common/Button";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { useAutomationStore } from "@/store";
import { getActionName } from "@/types/steps";
import { clsx } from "clsx";

export function AutomationDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const {
    currentAutomation: automation,
    runHistory,
    isLoading,
    error,
    loadAutomation,
    loadAutomationRuns,
    deleteAutomation,
  } = useAutomationStore();

  useEffect(() => {
    if (id) {
      loadAutomation(id);
      loadAutomationRuns(id);
    }
  }, [id, loadAutomation, loadAutomationRuns]);

  if (!automation) {
    return (
      <div className="p-8">
        {error && !isLoading ? (
          <div className="bg-danger/10 border border-danger/20 rounded-lg p-4">
            <p className="text-sm text-danger">{error}</p>
            <button
              onClick={() => navigate("/automations")}
              className="mt-3 text-sm text-text-secondary hover:text-text-primary underline"
            >
              Back to Automations
            </button>
          </div>
        ) : (
          <p className="text-text-muted">Loading automation...</p>
        )}
      </div>
    );
  }

  const handleDelete = async () => {
    if (window.confirm("Delete this automation? This cannot be undone.")) {
      try {
        await deleteAutomation(automation.id);
        navigate("/automations");
      } catch {
        // Error is already set in the store; stay on page.
      }
    }
  };

  return (
    <div className="p-8 max-w-4xl">
      <button
        onClick={() => navigate("/automations")}
        className="flex items-center gap-2 text-sm text-text-secondary hover:text-text-primary mb-6 transition-colors"
      >
        <ArrowLeft className="w-4 h-4" />
        Back to Automations
      </button>

      <div className="flex items-start justify-between mb-8">
        <div>
          <h1 className="text-2xl font-semibold mb-1">{automation.name}</h1>
          {automation.description && (
            <p className="text-sm text-text-secondary">
              {automation.description}
            </p>
          )}
        </div>
        <div className="flex gap-2">
          <Button onClick={() => navigate(`/replay/${automation.id}`)}>
            <Play className="w-4 h-4" />
            Run
          </Button>
          <Button variant="danger" onClick={handleDelete}>
            <Trash2 className="w-4 h-4" />
            Delete
          </Button>
        </div>
      </div>

      {/* Variables */}
      {automation.variables.length > 0 && (
        <div className="mb-8">
          <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-3">
            Variables
          </h2>
          <div className="bg-surface-secondary border border-border rounded-xl p-4 space-y-2">
            {automation.variables.map((v) => (
              <div key={v.id} className="flex items-center gap-3">
                <Variable className="w-4 h-4 text-accent" />
                <span className="text-sm font-medium">{v.name}</span>
                {v.defaultValue && (
                  <span className="text-xs text-text-muted">
                    default: {v.defaultValue}
                  </span>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Steps */}
      <div className="mb-8">
        <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-3">
          Steps ({automation.steps.length})
        </h2>
        <div className="bg-surface-secondary border border-border rounded-xl divide-y divide-border">
          {automation.steps.map((step, i) => (
            <div
              key={i}
              className={clsx(
                "flex items-center gap-4 px-5 py-3",
                step.isCritical && "bg-warning/5"
              )}
            >
              <span className="text-xs font-mono text-text-muted w-6 text-right shrink-0">
                {i + 1}
              </span>
              <div className="flex-1 min-w-0">
                <p className="text-sm">{step.description}</p>
                <p className="text-xs text-text-muted mt-0.5">
                  {getActionName(step.action)} in {step.targetApp}
                </p>
              </div>
              <div className="flex items-center gap-2 shrink-0">
                {step.isVariable && (
                  <span className="text-xs bg-accent/10 text-accent px-2 py-0.5 rounded">
                    Variable
                  </span>
                )}
                {step.isCritical && (
                  <span className="text-xs bg-warning/10 text-warning px-2 py-0.5 rounded flex items-center gap-1">
                    <AlertTriangle className="w-3 h-3" />
                    Critical
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Run History */}
      {runHistory.length > 0 && (
        <div>
          <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-3">
            Run History
          </h2>
          <div className="bg-surface-secondary border border-border rounded-xl divide-y divide-border">
            {runHistory.map((run) => (
              <div
                key={run.id}
                className="flex items-center justify-between px-5 py-3"
              >
                <div>
                  <p className="text-sm">
                    {new Date(run.startedAt).toLocaleString()}
                  </p>
                  {run.errorMessage && (
                    <p className="text-xs text-danger mt-0.5">
                      {run.errorMessage}
                    </p>
                  )}
                </div>
                <StatusIndicator
                  status={
                    run.status === "success"
                      ? "success"
                      : run.status === "failed"
                        ? "error"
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
