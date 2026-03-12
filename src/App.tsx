import { BrowserRouter, Routes, Route } from "react-router-dom";
import { Layout } from "@/components/layout/Layout";
import { Dashboard } from "@/pages/Dashboard";
import { WatchMode } from "@/pages/WatchMode";
import { Automations } from "@/pages/Automations";
import { AutomationDetail } from "@/pages/AutomationDetail";
import { ReplayView } from "@/pages/ReplayView";
import { RunHistory } from "@/pages/RunHistory";
import { Settings } from "@/pages/Settings";

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route element={<Layout />}>
          <Route path="/" element={<Dashboard />} />
          <Route path="/watch" element={<WatchMode />} />
          <Route path="/automations" element={<Automations />} />
          <Route path="/automations/:id" element={<AutomationDetail />} />
          <Route path="/replay/:id" element={<ReplayView />} />
          <Route path="/history" element={<RunHistory />} />
          <Route path="/settings" element={<Settings />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
