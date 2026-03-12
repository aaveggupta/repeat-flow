import { useEffect, useRef, useState } from "react";
import { useParams, useNavigate } from "react-router-dom";
import {
  ArrowLeft,
  Play,
  Square,
  CheckCircle,
  AlertTriangle,
} from "lucide-react";
import { Button } from "@/components/common/Button";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { useAutomationStore, useReplayStore } from "@/store";
import { getActionName } from "@/types/steps";
import { clsx } from "clsx";

export function ReplayView() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const {
    currentAutomation: automation,
    loadAutomation,
    isLoading: automationLoading,
    error: automationError,
  } = useAutomationStore();
  const {
    replayState,
    isReplaying,
    error,
    startReplay,
    approveStep,
    cancelReplay,
    pollState,
    pollDegraded,
  } = useReplayStore();

  const [variables, setVariables] = useState<Record<string, string>>({});
  const pollRef = useRef<ReturnType<typeof setTimeout>>(null);

  useEffect(() => {
    if (id) {
      loadAutomation(id);
    }
  }, [id, loadAutomation]);

  useEffect(() => {
    if (automation?.variables) {
      const defaults: Record<string, string> = {};
      automation.variables.forEach((v) => {
        defaults[v.name] = v.defaultValue ?? "";
      });
      setVariables(defaults);
    }
  }, [automation]);

  useEffect(() => {
    if (isReplaying) {
      let cancelled = false;
      const poll = async () => {
        if (cancelled) return;
        await pollState();
        if (!cancelled) {
          pollRef.current = setTimeout(poll, 500);
        }
      };
      pollRef.current = setTimeout(poll, 500);
      return () => {
        cancelled = true;
        if (pollRef.current) clearTimeout(pollRef.current);
      };
    }
  }, [isReplaying, pollState]);

  if (!automation) {
    return (
      <div className="p-8">
        {automationError && !automationLoading ? (
          <div className="bg-danger/10 border border-danger/20 rounded-lg p-4">
            <p className="text-sm text-danger">{automationError}</p>
            <button
              onClick={() => navigate("/automations")}
              className="mt-3 text-sm text-text-secondary hover:text-text-primary underline"
            >
              Back to Automations
            </button>
          </div>
        ) : (
          <p className="text-text-muted">Loading...</p>
        )}
      </div>
    );
  }

  const handleStart = () => {
    if (id) startReplay(id, variables);
  };

  return (
    <div className="p-8 max-w-4xl">
      <button
        onClick={() => navigate(`/automations/${id}`)}
        className="flex items-center gap-2 text-sm text-text-secondary hover:text-text-primary mb-6 transition-colors"
      >
        <ArrowLeft className="w-4 h-4" />
        Back to Automation
      </button>

      <h1 className="text-2xl font-semibold mb-1">
        Replay: {automation.name}
      </h1>
      <p className="text-sm text-text-secondary mb-8">
        {isReplaying
          ? "Replay in progress..."
          : "Configure variables and start replay"}
      </p>

      {pollDegraded && isReplaying && (
        <div className="bg-warning/10 border border-warning/20 rounded-lg p-3 mb-6 flex items-center gap-2">
          <AlertTriangle className="w-4 h-4 text-warning shrink-0" />
          <p className="text-sm text-warning">
            State polling is experiencing issues. Step progress may be delayed.
          </p>
        </div>
      )}

      {error && (
        <div className="bg-danger/10 border border-danger/20 rounded-lg p-3 mb-6">
          <p className="text-sm text-danger">{error}</p>
        </div>
      )}

      {/* Variables Input */}
      {automation.variables.length > 0 && !isReplaying && (
        <div className="mb-8">
          <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-3">
            Variables
          </h2>
          <div className="bg-surface-secondary border border-border rounded-xl p-5 space-y-4">
            {automation.variables.map((v) => (
              <div key={v.id}>
                <label className="block text-sm font-medium mb-1.5">
                  {v.name}
                </label>
                {v.description && (
                  <p className="text-xs text-text-muted mb-1.5">
                    {v.description}
                  </p>
                )}
                <input
                  type="text"
                  value={variables[v.name] ?? ""}
                  onChange={(e) =>
                    setVariables((prev) => ({
                      ...prev,
                      [v.name]: e.target.value,
                    }))
                  }
                  placeholder={v.defaultValue ?? `Enter ${v.name}...`}
                  className="w-full bg-surface border border-border rounded-lg px-3 py-2 text-sm text-text-primary placeholder-text-muted focus:outline-none focus:border-accent"
                />
              </div>
            ))}
          </div>
        </div>
      )}

      {/* Controls */}
      <div className="flex gap-3 mb-8">
        {!isReplaying ? (
          <Button onClick={handleStart} size="lg">
            <Play className="w-4 h-4" />
            Start Replay
          </Button>
        ) : (
          <>
            {replayState?.pausedForApproval && (
              <Button onClick={approveStep} size="lg">
                <CheckCircle className="w-4 h-4" />
                Approve & Continue
              </Button>
            )}
            <Button variant="danger" onClick={cancelReplay} size="lg">
              <Square className="w-4 h-4" />
              Stop
            </Button>
          </>
        )}
      </div>

      {/* Step Progress */}
      <div>
        <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-3">
          Steps
        </h2>
        <div className="bg-surface-secondary border border-border rounded-xl divide-y divide-border">
          {automation.steps.map((step, i) => {
            const isCurrentStep = replayState?.currentStep === i;
            const isCompleted =
              replayState && i < (replayState.currentStep ?? 0);
            const needsApproval =
              isCurrentStep && replayState?.pausedForApproval;

            return (
              <div
                key={i}
                className={clsx(
                  "flex items-center gap-4 px-5 py-3 transition-colors",
                  isCurrentStep && "bg-accent/5",
                  isCompleted && "opacity-50",
                  needsApproval && "bg-warning/5"
                )}
              >
                <span
                  className={clsx(
                    "w-6 h-6 rounded-full flex items-center justify-center text-xs font-mono shrink-0",
                    isCompleted
                      ? "bg-success/20 text-success"
                      : isCurrentStep
                        ? "bg-accent/20 text-accent"
                        : "bg-surface text-text-muted"
                  )}
                >
                  {isCompleted ? (
                    <CheckCircle className="w-3.5 h-3.5" />
                  ) : (
                    i + 1
                  )}
                </span>
                <div className="flex-1 min-w-0">
                  <p className="text-sm">{step.description}</p>
                  <p className="text-xs text-text-muted mt-0.5">
                    {getActionName(step.action)} in {step.targetApp}
                  </p>
                </div>
                {needsApproval && (
                  <div className="flex items-center gap-1 text-warning">
                    <AlertTriangle className="w-4 h-4" />
                    <span className="text-xs font-medium">Needs Approval</span>
                  </div>
                )}
                {isCurrentStep && !needsApproval && isReplaying && (
                  <StatusIndicator status="active" pulse label="Running" />
                )}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
