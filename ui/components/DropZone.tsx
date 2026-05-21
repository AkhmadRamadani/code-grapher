"use client";

import { useCallback, useRef, useState } from "react";
import type { RawGraphData } from "@/lib/types";

interface Props {
  onLoad: (data: RawGraphData, filename: string) => void;
}

export default function DropZone({ onLoad }: Props) {
  const [dragging, setDragging] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const parseFile = useCallback((file: File) => {
    setError(null);
    const reader = new FileReader();
    reader.onload = (e) => {
      try {
        const data: RawGraphData = JSON.parse(e.target?.result as string);
        if (!data.files && !data.widgets && !data.classes && !data.symbol_index) {
          setError('JSON must contain "files", "widgets", "classes", or "symbol_index" keys.');
          return;
        }
        onLoad(data, file.name);
      } catch {
        setError("Invalid JSON — could not parse file.");
      }
    };
    reader.readAsText(file);
  }, [onLoad]);

  const onDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    setDragging(false);
    const file = e.dataTransfer.files[0];
    if (file) parseFile(file);
  }, [parseFile]);

  return (
    <div style={{
      position: "fixed", inset: 0, display: "flex", alignItems: "center",
      justifyContent: "center", background: "var(--bg)"
    }}>
      {/* grid bg */}
      <div style={{
        position: "absolute", inset: 0, opacity: 0.04,
        backgroundImage: "linear-gradient(var(--border) 1px, transparent 1px), linear-gradient(90deg, var(--border) 1px, transparent 1px)",
        backgroundSize: "48px 48px"
      }} />

      <div style={{ position: "relative", width: 480, padding: "0 24px" }}>
        {/* title */}
        <div style={{ textAlign: "center", marginBottom: 40 }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "center", gap: 10, marginBottom: 12 }}>
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="var(--accent)" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              <circle cx="12" cy="5" r="2"/><circle cx="5" cy="19" r="2"/><circle cx="19" cy="19" r="2"/>
              <line x1="12" y1="7" x2="5" y2="17"/><line x1="12" y1="7" x2="19" y2="17"/>
            </svg>
            <span style={{ fontSize: 18, fontWeight: 600, fontFamily: "'IBM Plex Sans', sans-serif", color: "var(--text)", letterSpacing: "-0.3px" }}>
              Graph Viewer
            </span>
          </div>
          <p style={{ fontSize: 13, color: "var(--text-muted)", fontFamily: "'IBM Plex Sans', sans-serif" }}>
            Upload a code graph JSON to explore your project
          </p>
        </div>

        {/* drop zone */}
        <div
          onClick={() => inputRef.current?.click()}
          onDragOver={(e) => { e.preventDefault(); setDragging(true); }}
          onDragLeave={() => setDragging(false)}
          onDrop={onDrop}
          style={{
            border: `1.5px dashed ${dragging ? "var(--accent)" : "var(--border-hover)"}`,
            borderRadius: 12,
            background: dragging ? "var(--accent-dim)" : "var(--surface)",
            padding: "48px 32px",
            textAlign: "center",
            cursor: "pointer",
            transition: "all 0.15s",
          }}
        >
          <svg width="40" height="40" viewBox="0 0 24 24" fill="none" stroke={dragging ? "var(--accent)" : "var(--text-muted)"} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" style={{ margin: "0 auto 16px", display: "block", transition: "stroke 0.15s" }}>
            <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>
            <polyline points="17 8 12 3 7 8"/>
            <line x1="12" y1="3" x2="12" y2="15"/>
          </svg>
          <p style={{ fontSize: 14, fontFamily: "'IBM Plex Sans', sans-serif", color: dragging ? "var(--accent)" : "var(--text)", fontWeight: 500, marginBottom: 6, transition: "color 0.15s" }}>
            {dragging ? "Drop it!" : "Drop your JSON here"}
          </p>
          <p style={{ fontSize: 12, color: "var(--text-muted)", fontFamily: "'IBM Plex Sans', sans-serif" }}>
            or click to browse
          </p>
          <input
            ref={inputRef}
            type="file"
            accept=".json"
            style={{ display: "none" }}
            onChange={(e) => { const f = e.target.files?.[0]; if (f) parseFile(f); }}
          />
        </div>

        {error && (
          <div style={{
            marginTop: 12, padding: "10px 14px", borderRadius: 8,
            background: "rgba(255,80,80,0.1)", border: "1px solid rgba(255,80,80,0.25)",
            color: "#ff8080", fontSize: 12, fontFamily: "'IBM Plex Sans', sans-serif"
          }}>
            {error}
          </div>
        )}

        {/* supported keys hint */}
        <div style={{ marginTop: 28, display: "flex", justifyContent: "center", gap: 16, flexWrap: "wrap" }}>
          {["files", "classes", "routes", "widgets"].map(k => (
            <div key={k} style={{ display: "flex", alignItems: "center", gap: 6 }}>
              <div style={{ width: 6, height: 6, borderRadius: "50%", background: "var(--border-hover)" }} />
              <span style={{ fontSize: 11, color: "var(--text-muted)", fontFamily: "'IBM Plex Mono', monospace" }}>{k}</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
