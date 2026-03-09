import { useEffect } from "react";
import { TopBar } from "@/components/layout/TopBar";
import { Sidebar } from "@/components/layout/Sidebar";
import { MainPanel } from "@/components/layout/MainPanel";
import { DetailPanel } from "@/components/layout/DetailPanel";
import { TerminalPanel } from "@/components/layout/TerminalPanel";
import { setupRealtimeInvalidation } from "@/lib/query/mutations";
import { queryClient } from "@/lib/query/queryClient";

function App() {
  useEffect(() => {
    setupRealtimeInvalidation(queryClient);
  }, []);

  return (
    <div className="h-screen flex flex-col">
      <TopBar />
      <div className="flex flex-1 overflow-hidden">
        <Sidebar />
        <MainPanel />
        <DetailPanel />
      </div>
      <TerminalPanel />
    </div>
  );
}

export default App;
