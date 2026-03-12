import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import {
  Sparkles,
  Variable,
  Shield,
} from "lucide-react";
import { clsx } from "clsx";
import { Modal } from "@/components/common/Modal";
import { Button } from "@/components/common/Button";
import { useAutomationStore } from "@/store";
import type { DetectionResult } from "@/api/capture";
import type { WorkflowStep } from "@/types/steps";
import type { AutomationVariable } from "@/types/automation";
import { getActionName } from "@/types/steps";

interface SaveAutomationModalProps {
  isOpen: boolean;
  onClose: () => void;
  detectionResult: DetectionResult;
  targetApps: string[];
}

export function SaveAutomationModal({
  isOpen,
  onClose,
  detectionResult,
  targetApps,
}: SaveAutomationModalProps) {
  const navigate = useNavigate();
  const createAutomation = useAutomationStore((s) => s.createAutomation);

  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [steps, setSteps] = useState<WorkflowStep[]>([]);
  const [isSaving, setIsSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  useEffect(() => {
    setSteps(
      detectionResult.suggestedSteps.map((step, i) => ({
        ...step,
        isVariable: detectionResult.variableIndices.includes(i),
        variableName: detectionResult.variableIndices.includes(i)
          ? `input_${i + 1}`
          : null,
      }))
    );
    setName("");
    setDescription("");
    setIsSaving(false);
    setSaveError(null);
  }, [detectionResult]);

  const confidence = Math.round(detectionResult.confidence * 100);

  const toggleVariable = (index: number) => {
    setSteps((prev) =>
      prev.map((s) =>
        s.index === index
          ? {
              ...s,
              isVariable: !s.isVariable,
              variableName: !s.isVariable ? `input_${index + 1}` : null,
            }
          : s
      )
    );
  };

  const toggleCritical = (index: number) => {
    setSteps((prev) =>
      prev.map((s) =>
        s.index === index ? { ...s, isCritical: !s.isCritical } : s
      )
    );
  };

  const updateVariableName = (index: number, varName: string) => {
    setSteps((prev) =>
      prev.map((s) =>
        s.index === index ? { ...s, variableName: varName } : s
      )
    );
  };

  const canSave =
    name.trim().length > 0 &&
    steps
      .filter((s) => s.isVariable)
      .every((s) => s.variableName && s.variableName.trim().length > 0);

  const handleSave = async () => {
    if (!canSave) return;
    setIsSaving(true);

    setSaveError(null);
    try {
      const variableSteps = steps.filter(
        (s) => s.isVariable && s.variableName
      );

      // Group by variable name
      const varMap = new Map<string, number[]>();
      for (const s of variableSteps) {
        const existing = varMap.get(s.variableName!) ?? [];
        existing.push(s.index);
        varMap.set(s.variableName!, existing);
      }

      const variables: AutomationVariable[] = Array.from(varMap.entries()).map(
        ([varName, indices]) => ({
          id: crypto.randomUUID(),
          name: varName,
          description: null,
          defaultValue: extractDefaultValue(
            steps.find((s) => s.index === indices[0])!
          ),
          stepIndices: indices,
        })
      );

      const automation = await createAutomation({
        name: name.trim(),
        description: description.trim() || undefined,
        steps,
        variables,
        targetApps,
      });

      navigate(`/automations/${automation.id}`);
    } catch (e) {
      setSaveError(e instanceof Error ? e.message : String(e));
      setIsSaving(false);
    }
  };

  return (
    <Modal
      isOpen={isOpen}
      onClose={onClose}
      title="Save Automation"
      maxWidth="max-w-2xl"
    >
      <div className="px-6 py-5 space-y-5">
        {/* Confidence Banner */}
        <div
          className={clsx(
            "rounded-xl px-4 py-3 flex items-center gap-3",
            confidence >= 80
              ? "bg-success/10 border border-success/20"
              : confidence >= 60
                ? "bg-warning/10 border border-warning/20"
                : "bg-danger/10 border border-danger/20"
          )}
        >
          <Sparkles
            className={clsx(
              "w-5 h-5 shrink-0",
              confidence >= 80
                ? "text-success"
                : confidence >= 60
                  ? "text-warning"
                  : "text-danger"
            )}
          />
          <div>
            <p className="text-sm font-medium">
              Pattern detected with {confidence}% confidence
            </p>
            <p className="text-xs text-text-muted mt-0.5">
              Found {detectionResult.repetitionCount} repetitions across{" "}
              {detectionResult.suggestedSteps.length} steps
            </p>
          </div>
        </div>

        {/* Name */}
        <div>
          <label className="block text-sm font-medium mb-1.5">
            Automation Name <span className="text-danger">*</span>
          </label>
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="e.g., Update CRM from spreadsheet"
            className="w-full bg-surface border border-border rounded-lg px-3 py-2 text-sm text-text-primary placeholder-text-muted focus:outline-none focus:border-accent"
            autoFocus
          />
        </div>

        {/* Description */}
        <div>
          <label className="block text-sm font-medium mb-1.5">
            Description{" "}
            <span className="text-text-muted font-normal">(optional)</span>
          </label>
          <input
            type="text"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Brief description of what this automation does"
            className="w-full bg-surface border border-border rounded-lg px-3 py-2 text-sm text-text-primary placeholder-text-muted focus:outline-none focus:border-accent"
          />
        </div>

        {/* Steps Editor */}
        <div>
          <div className="flex items-center justify-between mb-2">
            <label className="text-sm font-medium">
              Steps ({steps.length})
            </label>
            <p className="text-xs text-text-muted">
              Toggle fields that change between runs
            </p>
          </div>

          <div className="bg-surface border border-border rounded-xl divide-y divide-border max-h-64 overflow-y-auto">
            {steps.map((step) => (
              <div key={step.index} className="px-4 py-3">
                <div className="flex items-start gap-3">
                  <span className="text-xs font-mono text-text-muted w-5 text-right mt-0.5 shrink-0">
                    {step.index + 1}
                  </span>
                  <div className="flex-1 min-w-0">
                    <p className="text-sm">{step.description}</p>
                    <p className="text-xs text-text-muted mt-0.5">
                      {getActionName(step.action)} in {step.targetApp}
                    </p>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0">
                    <button
                      onClick={() => toggleVariable(step.index)}
                      className={clsx(
                        "flex items-center gap-1 px-2 py-1 rounded text-xs transition-colors",
                        step.isVariable
                          ? "bg-accent/20 text-accent"
                          : "bg-surface-elevated text-text-muted hover:text-text-secondary"
                      )}
                      title="Mark as variable (changes between runs)"
                    >
                      <Variable className="w-3 h-3" />
                      Var
                    </button>
                    <button
                      onClick={() => toggleCritical(step.index)}
                      className={clsx(
                        "flex items-center gap-1 px-2 py-1 rounded text-xs transition-colors",
                        step.isCritical
                          ? "bg-warning/20 text-warning"
                          : "bg-surface-elevated text-text-muted hover:text-text-secondary"
                      )}
                      title="Mark as critical (requires approval during replay)"
                    >
                      <Shield className="w-3 h-3" />
                      Critical
                    </button>
                  </div>
                </div>

                {step.isVariable && (
                  <div className="mt-2 ml-8">
                    <input
                      type="text"
                      value={step.variableName ?? ""}
                      onChange={(e) =>
                        updateVariableName(step.index, e.target.value)
                      }
                      placeholder="Variable name..."
                      className="w-48 bg-surface-elevated border border-border rounded px-2 py-1 text-xs text-text-primary placeholder-text-muted focus:outline-none focus:border-accent"
                    />
                  </div>
                )}
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Error Banner */}
      {saveError && (
        <div className="mx-6 mb-2 rounded-lg bg-danger/10 border border-danger/20 px-4 py-2 text-sm text-danger">
          Failed to save: {saveError}
        </div>
      )}

      {/* Footer */}
      <div className="flex items-center justify-end gap-3 px-6 py-4 border-t border-border shrink-0">
        <Button variant="secondary" onClick={onClose}>
          Cancel
        </Button>
        <Button
          onClick={handleSave}
          disabled={!canSave}
          isLoading={isSaving}
        >
          <Sparkles className="w-4 h-4" />
          Save Automation
        </Button>
      </div>
    </Modal>
  );
}

function extractDefaultValue(step: WorkflowStep): string | null {
  if ("type" in step.action) {
    return (step.action as { type: { text: string } }).type.text || null;
  }
  if ("keyCombo" in step.action) {
    return (
      (step.action as { keyCombo: { keys: string[] } }).keyCombo.keys.join(
        "+"
      ) || null
    );
  }
  return null;
}
