import { useEffect } from "react";
import { useNavigate } from "react-router-dom";
import { Zap, Play, Trash2, Clock } from "lucide-react";
import { Button } from "@/components/common/Button";
import { EmptyState } from "@/components/common/EmptyState";
import { useAutomationStore } from "@/store";

export function Automations() {
  const navigate = useNavigate();
  const { automations, isLoading, error, loadAutomations, deleteAutomation, clearError } =
    useAutomationStore();

  useEffect(() => {
    loadAutomations();
  }, [loadAutomations]);

  const handleDelete = async (id: string, e: React.MouseEvent) => {
    e.stopPropagation();
    if (window.confirm("Delete this automation? This cannot be undone.")) {
      try {
        await deleteAutomation(id);
      } catch {
        // Error is already set in the store; stay on page.
      }
    }
  };

  if (isLoading && automations.length === 0) {
    return (
      <div className="p-8 flex items-center justify-center h-64">
        <div className="text-text-muted">Loading...</div>
      </div>
    );
  }

  return (
    <div className="p-8 max-w-4xl">
      <div className="flex items-center justify-between mb-8">
        <div>
          <h1 className="text-2xl font-semibold mb-1">Automations</h1>
          <p className="text-sm text-text-secondary">
            Your saved workflows ready to replay
          </p>
        </div>
        <Button onClick={() => navigate("/watch")}>
          <Zap className="w-4 h-4" />
          Create New
        </Button>
      </div>

      {error && (
        <div className="bg-danger/10 border border-danger/20 rounded-lg p-3 mb-6 flex items-center justify-between">
          <p className="text-sm text-danger">{error}</p>
          <button
            onClick={clearError}
            className="text-danger hover:opacity-70"
          >
            &times;
          </button>
        </div>
      )}

      {automations.length === 0 ? (
        <EmptyState
          icon={<Zap className="w-12 h-12" />}
          title="No automations yet"
          description="Start Watch Mode and perform a repetitive workflow 2-3 times. RepeatFlow will detect the pattern and suggest saving it."
          action={
            <Button onClick={() => navigate("/watch")}>
              Start Watching
            </Button>
          }
        />
      ) : (
        <div className="space-y-3">
          {automations.map((automation) => (
            <div
              key={automation.id}
              onClick={() => navigate(`/automations/${automation.id}`)}
              className="bg-surface-secondary border border-border rounded-xl p-5 hover:border-border-light transition-colors cursor-pointer group"
            >
              <div className="flex items-start justify-between">
                <div className="flex-1 min-w-0">
                  <h3 className="font-medium text-text-primary truncate">
                    {automation.name}
                  </h3>
                  {automation.description && (
                    <p className="text-sm text-text-secondary mt-1 line-clamp-2">
                      {automation.description}
                    </p>
                  )}
                  <div className="flex items-center gap-4 mt-3">
                    <span className="text-xs text-text-muted flex items-center gap-1">
                      <Zap className="w-3 h-3" />
                      {automation.steps.length} steps
                    </span>
                    <span className="text-xs text-text-muted flex items-center gap-1">
                      <Play className="w-3 h-3" />
                      {automation.runCount} runs
                    </span>
                    <span className="text-xs text-text-muted flex items-center gap-1">
                      <Clock className="w-3 h-3" />
                      {new Date(automation.updatedAt).toLocaleDateString()}
                    </span>
                  </div>
                </div>

                <div className="flex items-center gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                  <Button
                    size="sm"
                    onClick={(e) => {
                      e.stopPropagation();
                      navigate(`/replay/${automation.id}`);
                    }}
                  >
                    <Play className="w-3 h-3" />
                    Run
                  </Button>
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={(e) => handleDelete(automation.id, e)}
                  >
                    <Trash2 className="w-3 h-3" />
                  </Button>
                </div>
              </div>

              {automation.targetApps.length > 0 && (
                <div className="flex gap-2 mt-3">
                  {automation.targetApps.map((app) => (
                    <span
                      key={app}
                      className="text-xs bg-surface-elevated px-2 py-0.5 rounded text-text-muted"
                    >
                      {app}
                    </span>
                  ))}
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
