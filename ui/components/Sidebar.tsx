"use client";

import type { GraphMeta, ViewMode } from "@/lib/types";

const KIND_COLOR: Record<string, string> = {
  file: "#4db8ff", widget: "#b47cff", class: "#3dd68c", enum: "#ffab40",
  abstract: "#ff7eb3", route: "#ff6b6b", function: "#ffd93d",
};

interface Props {
  meta: GraphMeta;
  filename: string;
  viewMode: ViewMode;
  availableModes: ViewMode[];
  onViewMode: (m: ViewMode) => void;
  folderFilter: string;
  onFolderFilter: (f: string) => void;
  folders: string[];
  nodeCount: number;
  edgeCount: number;
  onReset: () => void;
}

export default function Sidebar({
  meta, filename, viewMode, availableModes, onViewMode,
  folderFilter, onFolderFilter, folders,
  nodeCount, edgeCount, onReset,
}: Props) {
  const stat = (val: string | number | undefined, label: string) => (
    <div style={{ background: "var(--surface2)", borderRadius: 8, padding: "10px 12px" }}>
      <div style={{ fontSize: 18, fontWeight: 600, color: "var(--accent)", fontFamily: "'IBM Plex Sans', sans-serif", lineHeight: 1 }}>{val ?? "—"}</div>
      <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1, marginTop: 4 }}>{label}</div>
    </div>
  );

  // Determine which stats to show based on meta
  const totalFiles = meta.total_files ?? meta.dart_files;
  const totalLines = meta.total_lines;
  const totalClasses = meta.total_classes;
  const totalFunctions = meta.total_functions;
  const totalRoutes = meta.total_routes;
  const totalWidgets = meta.total_widgets;
  const languages = meta.languages;

  return (
    <aside style={{
      width: 260, flexShrink: 0, height: "100vh", display: "flex", flexDirection: "column",
      background: "rgba(13,13,20,0.96)", borderRight: "1px solid var(--border)",
      overflow: "hidden",
    }}>
      {/* header */}
      <div style={{ padding: "18px 16px 14px", borderBottom: "1px solid var(--border)" }}>
        <div style={{ display: "flex", alignItems: "center", gap: 8, marginBottom: 10 }}>
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><circle cx="19" cy="19" r="2"/>
            <line x1="12" y1="7" x2="5" y2="17"/><line x1="12" y1="7" x2="19" y2="17"/>
          </svg>
          <span style={{ fontSize: 13, fontWeight: 600, fontFamily: "'IBM Plex Sans', sans-serif", color: "var(--text)" }}>Graph Viewer</span>
          <button
            onClick={onReset}
            title="Load another file"
            style={{
              marginLeft: "auto", background: "none", border: "1px solid var(--border)",
              color: "var(--text-muted)", borderRadius: 6, padding: "3px 8px",
              cursor: "pointer", fontSize: 11, fontFamily: "inherit", transition: "all 0.15s"
            }}
            onMouseEnter={e => { (e.target as HTMLElement).style.borderColor = "var(--border-hover)"; (e.target as HTMLElement).style.color = "var(--text)"; }}
            onMouseLeave={e => { (e.target as HTMLElement).style.borderColor = "var(--border)"; (e.target as HTMLElement).style.color = "var(--text-muted)"; }}
          >
            ↩ reset
          </button>
        </div>
        <div style={{ fontSize: 11, color: "var(--text-dim)", fontFamily: "'IBM Plex Mono', monospace", wordBreak: "break-all" }}>{filename}</div>
      </div>

      {/* view mode */}
      <div style={{ padding: "14px 16px", borderBottom: "1px solid var(--border)" }}>
        <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 8 }}>View Mode</div>
        <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
          {availableModes.map(m => (
            <button key={m} onClick={() => onViewMode(m)} style={{
              flex: 1, minWidth: 50, padding: "7px 0",
              background: viewMode === m ? "var(--accent)" : "var(--surface2)",
              border: "none", borderRadius: 6, cursor: "pointer",
              color: viewMode === m ? "#fff" : "var(--text-muted)",
              fontSize: 11, fontFamily: "'IBM Plex Mono', monospace",
              textTransform: "capitalize", transition: "all 0.15s",
              boxShadow: viewMode === m ? "0 0 14px rgba(108,99,255,0.35)" : "none",
            }}>{m}</button>
          ))}
        </div>
      </div>

      {/* graph stats */}
      <div style={{ padding: "14px 16px", borderBottom: "1px solid var(--border)" }}>
        <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 10 }}>Stats</div>
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 8 }}>
          {stat(nodeCount, "nodes")}
          {stat(edgeCount, "edges")}
          {totalFiles !== undefined && stat(totalFiles, "files")}
          {totalLines !== undefined && stat(totalLines > 1000 ? Math.round(totalLines / 1000) + "k" : totalLines, "lines")}
          {totalClasses !== undefined && stat(totalClasses, "classes")}
          {totalFunctions !== undefined && stat(totalFunctions, "functions")}
          {totalRoutes !== undefined && stat(totalRoutes, "routes")}
          {totalWidgets !== undefined && stat(totalWidgets, "widgets")}
        </div>
      </div>

      {/* languages */}
      {languages && Object.keys(languages).length > 0 && (
        <div style={{ padding: "14px 16px", borderBottom: "1px solid var(--border)" }}>
          <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 8 }}>Languages</div>
          <div style={{ display: "flex", flexDirection: "column", gap: 5 }}>
            {Object.entries(languages).sort((a, b) => b[1] - a[1]).map(([lang, count]) => (
              <div key={lang} style={{ display: "flex", justifyContent: "space-between", fontSize: 11, fontFamily: "'IBM Plex Mono', monospace" }}>
                <span style={{ color: "var(--text-dim)", textTransform: "capitalize" }}>{lang}</span>
                <span style={{ color: "var(--text-muted)" }}>{count} files</span>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* folder filter */}
      {folders.length > 0 && (
        <div style={{ padding: "14px 16px", borderBottom: "1px solid var(--border)" }}>
          <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 8 }}>Folder Filter</div>
          <select
            value={folderFilter}
            onChange={e => onFolderFilter(e.target.value)}
            style={{ width: "100%" }}
          >
            <option value="">All folders</option>
            {folders.slice(0, 80).map(f => (
              <option key={f} value={f}>{f}</option>
            ))}
          </select>
        </div>
      )}

      {/* legend */}
      <div style={{ padding: "14px 16px", flex: 1, overflow: "auto" }}>
        <div style={{ fontSize: 10, color: "var(--text-muted)", textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 10 }}>Legend</div>
        <div style={{ display: "flex", flexDirection: "column", gap: 7 }}>
          {Object.entries(KIND_COLOR).map(([kind, color]) => (
            <div key={kind} style={{ display: "flex", alignItems: "center", gap: 9 }}>
              <div style={{ width: 8, height: 8, borderRadius: "50%", background: color, flexShrink: 0, boxShadow: `0 0 5px ${color}55` }} />
              <span style={{ fontSize: 12, color: "var(--text-dim)", textTransform: "capitalize" }}>{kind}</span>
            </div>
          ))}
        </div>
      </div>

      {/* footer hint */}
      <div style={{ padding: "12px 16px", borderTop: "1px solid var(--border)" }}>
        <div style={{ fontSize: 10, color: "var(--border-hover)", lineHeight: 1.8 }}>
          scroll to zoom · drag to pan<br />drag nodes to reposition
        </div>
      </div>
    </aside>
  );
}
