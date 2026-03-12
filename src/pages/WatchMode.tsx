import { useEffect, useRef } from "react";
import { Eye, EyeOff, RefreshCw, Search } from "lucide-react";
import { Button } from "@/components/common/Button";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { EmptyState } from "@/components/common/EmptyState";
import { useCaptureStore } from "@/store";
import { clsx } from "clsx";

export function WatchMode() {
  const {
    isCapturing,
    currentSession,
    recentEvents,
    runningApps,
    selectedApps,
    isLoading,
    error,
    loadRunningApps,
    toggleAppSelection,
    startCapture,
    stopCapture,
    pollEvents,
    analyzeSession,
    clearError,
  } = useCaptureStore();

  const pollRef = useRef<ReturnType<typeof setInterval>>(null);

  useEffect(() => {
    loadRunningApps();
  }, [loadRunningApps]);

  useEffect(() => {
    if (isCapturing) {
      pollRef.current = setInterval(pollEvents, 1000);
      return () => {
        if (pollRef.current) clearInterval(pollRef.current);
      };
    }
  }, [isCapturing, pollEvents]);

  const handleStop = async () => {
    await stopCapture();
    if (currentSession?.id) {
      await analyzeSession(currentSession.id);
    }
  };

  return (
    <div className="p-8 max-w-5xl">
      <div className="flex items-center justify-between mb-8">
        <div>
          <h1 className="text-2xl font-semibold mb-1">Watch Mode</h1>
          <p className="text-sm text-text-secondary">
            Select apps to observe and start recording your workflow
          </p>
        </div>
        {isCapturing ? (
          <Button variant="danger" onClick={handleStop} isLoading={isLoading}>
            <EyeOff className="w-4 h-4" />
            Stop Watching
          </Button>
        ) : (
          <Button
            onClick={startCapture}
            disabled={selectedApps.length === 0}
            isLoading={isLoading}
          >
            <Eye className="w-4 h-4" />
            Start Watching
          </Button>
        )}
      </div>

      {error && (
        <div className="bg-danger/10 border border-danger/20 rounded-lg p-3 mb-6 flex items-center justify-between">
          <p className="text-sm text-danger">{error}</p>
          <button onClick={clearError} className="text-danger hover:opacity-70">
            &times;
          </button>
        </div>
      )}

      <div className="grid grid-cols-2 gap-6">
        {/* App Selector */}
        <div>
          <div className="flex items-center justify-between mb-4">
            <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider">
              Running Apps
            </h2>
            <button
              onClick={loadRunningApps}
              className="text-text-muted hover:text-text-secondary transition-colors"
            >
              <RefreshCw className="w-4 h-4" />
            </button>
          </div>

          {runningApps.length === 0 ? (
            <EmptyState
              icon={<Search className="w-10 h-10" />}
              title="No apps detected"
              description="Make sure you have apps running and permissions are granted"
            />
          ) : (
            <div className="space-y-1 max-h-96 overflow-y-auto pr-1">
              {runningApps.map((app) => (
                <button
                  key={app.pid}
                  onClick={() => toggleAppSelection(app.name)}
                  disabled={isCapturing}
                  className={clsx(
                    "w-full flex items-center justify-between px-4 py-2.5 rounded-lg text-sm transition-colors text-left",
                    selectedApps.includes(app.name)
                      ? "bg-accent/10 border border-accent/30 text-accent"
                      : "bg-surface-secondary border border-border hover:bg-surface-hover text-text-primary",
                    isCapturing && "opacity-60 cursor-not-allowed"
                  )}
                >
                  <span className="truncate">{app.name}</span>
                  <span className="text-xs text-text-muted shrink-0 ml-2">
                    {app.windows.length} window{app.windows.length !== 1 && "s"}
                  </span>
                </button>
              ))}
            </div>
          )}

          {selectedApps.length > 0 && !isCapturing && (
            <p className="text-xs text-text-muted mt-3">
              {selectedApps.length} app{selectedApps.length !== 1 && "s"} selected
            </p>
          )}
        </div>

        {/* Live Event Feed */}
        <div>
          <h2 className="text-sm font-medium text-text-secondary uppercase tracking-wider mb-4">
            {isCapturing ? "Live Events" : "Event Feed"}
          </h2>

          {isCapturing && currentSession && (
            <div className="bg-success/10 border border-success/20 rounded-lg px-4 py-3 mb-4 flex items-center gap-3">
              <StatusIndicator status="active" pulse />
              <div>
                <p className="text-sm font-medium text-success">Recording</p>
                <p className="text-xs text-text-muted">
                  {currentSession.eventCount} events captured
                </p>
              </div>
            </div>
          )}

          <div className="bg-surface-secondary border border-border rounded-xl max-h-96 overflow-y-auto">
            {recentEvents.length === 0 ? (
              <div className="p-8 text-center">
                <p className="text-sm text-text-muted">
                  {isCapturing
                    ? "Waiting for events..."
                    : "Start watching to see events"}
                </p>
              </div>
            ) : (
              <div className="divide-y divide-border">
                {recentEvents
                  .slice()
                  .reverse()
                  .map((event) => (
                    <div key={event.id} className="px-4 py-2.5">
                      <div className="flex items-center justify-between">
                        <span className="text-xs font-mono text-accent">
                          {event.eventType}
                        </span>
                        <span className="text-xs text-text-muted">
                          {new Date(event.timestamp).toLocaleTimeString()}
                        </span>
                      </div>
                      <p className="text-xs text-text-secondary mt-0.5 truncate">
                        {event.appName}
                        {event.target?.title && ` / ${event.target.title}`}
                      </p>
                    </div>
                  ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
