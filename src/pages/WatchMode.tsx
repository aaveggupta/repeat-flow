import { useEffect, useRef, useState } from "react";
import {
  Eye,
  EyeOff,
  RefreshCw,
  Search,
  Loader2,
  AlertTriangle,
  Sparkles,
} from "lucide-react";
import { Button } from "@/components/common/Button";
import { StatusIndicator } from "@/components/common/StatusIndicator";
import { EmptyState } from "@/components/common/EmptyState";
import { SaveAutomationModal } from "@/components/watch/SaveAutomationModal";
import { useCaptureStore } from "@/store";
import { clsx } from "clsx";

export function WatchMode() {
  const {
    isCapturing,
    currentSession,
    recentEvents,
    runningApps,
    selectedApps,
    detectionResult,
    isLoading,
    error,
    pollDegraded,
    loadRunningApps,
    toggleAppSelection,
    startCapture,
    stopCapture,
    pollEvents,
    analyzeSession,
    resetSession,
    clearError,
  } = useCaptureStore();

  const pollRef = useRef<ReturnType<typeof setTimeout>>(null);
  const [showSaveModal, setShowSaveModal] = useState(false);
  const [isAnalyzing, setIsAnalyzing] = useState(false);

  useEffect(() => {
    loadRunningApps();
  }, [loadRunningApps]);

  useEffect(() => {
    if (isCapturing) {
      let cancelled = false;
      const poll = async () => {
        if (cancelled) return;
        await pollEvents();
        if (!cancelled) {
          pollRef.current = setTimeout(poll, 1000);
        }
      };
      pollRef.current = setTimeout(poll, 1000);
      return () => {
        cancelled = true;
        if (pollRef.current) clearTimeout(pollRef.current);
      };
    }
  }, [isCapturing, pollEvents]);

  // Open save modal when repetition is detected
  useEffect(() => {
    if (detectionResult?.isRepetitive) {
      setShowSaveModal(true);
    }
  }, [detectionResult]);

  const handleStop = async () => {
    const sessionId = currentSession?.id;
    const stopped = await stopCapture();
    if (stopped && sessionId) {
      setIsAnalyzing(true);
      await analyzeSession(sessionId);
      // Always clear — if analysis failed, detectionResult won't change
      // and the useEffect won't fire, leaving isAnalyzing stuck.
      setIsAnalyzing(false);
    }
  };

  const handleTryAgain = () => {
    resetSession();
    setIsAnalyzing(false);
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
        <div className="flex items-center gap-3">
          {/* Show "Review Results" button if modal was dismissed */}
          {detectionResult?.isRepetitive && !showSaveModal && !isCapturing && (
            <Button
              variant="secondary"
              onClick={() => setShowSaveModal(true)}
            >
              <Sparkles className="w-4 h-4" />
              Review Pattern
            </Button>
          )}

          {isCapturing ? (
            <Button
              variant="danger"
              onClick={handleStop}
              isLoading={isLoading}
            >
              <EyeOff className="w-4 h-4" />
              Stop Watching
            </Button>
          ) : (
            <Button
              onClick={startCapture}
              disabled={selectedApps.length === 0 || isAnalyzing}
              isLoading={isLoading}
            >
              <Eye className="w-4 h-4" />
              Start Watching
            </Button>
          )}
        </div>
      </div>

      {pollDegraded && isCapturing && (
        <div className="bg-warning/10 border border-warning/20 rounded-lg p-3 mb-6 flex items-center gap-2">
          <AlertTriangle className="w-4 h-4 text-warning shrink-0" />
          <p className="text-sm text-warning">
            Event polling is experiencing issues. Live events may be delayed.
          </p>
        </div>
      )}

      {isCapturing && currentSession && currentSession.droppedEvents > 0 && (
        <div className="bg-warning/10 border border-warning/20 rounded-lg p-3 mb-6 flex items-center gap-2">
          <AlertTriangle className="w-4 h-4 text-warning shrink-0" />
          <p className="text-sm text-warning">
            {currentSession.droppedEvents} event{currentSession.droppedEvents !== 1 && "s"} dropped due to high event volume. Some actions may not be recorded.
          </p>
        </div>
      )}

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

      {/* Analyzing indicator */}
      {isAnalyzing && (
        <div className="bg-accent/10 border border-accent/20 rounded-xl p-5 mb-6 flex items-center gap-4">
          <Loader2 className="w-5 h-5 text-accent animate-spin" />
          <div>
            <p className="text-sm font-medium text-accent">
              Analyzing your workflow...
            </p>
            <p className="text-xs text-text-muted mt-0.5">
              Looking for repeated patterns in the captured events
            </p>
          </div>
        </div>
      )}

      {/* No repetition detected banner */}
      {detectionResult && !detectionResult.isRepetitive && !isAnalyzing && (
        <div className="bg-warning/10 border border-warning/20 rounded-xl p-5 mb-6 flex items-start gap-3">
          <AlertTriangle className="w-5 h-5 text-warning shrink-0 mt-0.5" />
          <div className="flex-1">
            <p className="text-sm font-medium text-warning">
              No repetition pattern detected
            </p>
            <p className="text-xs text-text-secondary mt-1">
              Try performing the same workflow 2-3 times with consistent steps.
              Make sure to repeat the exact same sequence of clicks and typing.
            </p>
            <Button
              variant="secondary"
              size="sm"
              className="mt-3"
              onClick={handleTryAgain}
            >
              Try Again
            </Button>
          </div>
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
                    {app.windows.length} window
                    {app.windows.length !== 1 && "s"}
                  </span>
                </button>
              ))}
            </div>
          )}

          {selectedApps.length > 0 && !isCapturing && (
            <p className="text-xs text-text-muted mt-3">
              {selectedApps.length} app
              {selectedApps.length !== 1 && "s"} selected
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
                  {currentSession.droppedEvents > 0 && (
                    <span className="text-warning ml-1">
                      ({currentSession.droppedEvents} dropped)
                    </span>
                  )}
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

      {/* Save Automation Modal */}
      {detectionResult && detectionResult.isRepetitive && (
        <SaveAutomationModal
          isOpen={showSaveModal}
          onClose={() => setShowSaveModal(false)}
          detectionResult={detectionResult}
          targetApps={selectedApps}
        />
      )}
    </div>
  );
}
