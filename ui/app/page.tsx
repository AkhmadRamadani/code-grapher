"use client";

import { useState, useMemo, useCallback, useRef, useEffect } from "react";
import dynamic from "next/dynamic";
import type { RawGraphData, ViewMode, GraphNode } from "@/lib/types";
import { getGraph, getFolders, getAvailableModes } from "@/lib/processGraph";
import DropZone from "@/components/DropZone";
import Sidebar from "@/components/Sidebar";
import Tooltip from "@/components/Tooltip";

const GraphCanvas = dynamic(() => import("@/components/GraphCanvas"), { ssr: false });

interface TooltipState {
  node: GraphNode;
  x: number;
  y: number;
}

export default function Page() {
  const [graphData, setGraphData] = useState<RawGraphData | null>(null);
  const [filename, setFilename] = useState("");
  const [viewMode, setViewMode] = useState<ViewMode>("files");
  const [folderFilter, setFolderFilter] = useState("");
  const [tooltip, setTooltip] = useState<TooltipState | null>(null);
  const [pinned, setPinned] = useState<TooltipState | null>(null);
  const canvasRef = useRef<HTMLDivElement>(null);

  const handleLoad = useCallback((data: RawGraphData, name: string) => {
    setGraphData(data);
    setFilename(name);
    const modes = getAvailableModes(data);
    setViewMode(modes[0] ?? "files");
    setFolderFilter("");
  }, []);

  const handleReset = useCallback(() => {
    setGraphData(null);
    setFilename("");
    setTooltip(null);
    setPinned(null);
  }, []);

  const handleViewMode = useCallback((m: ViewMode) => {
    setViewMode(m);
    setFolderFilter("");
    setTooltip(null);
    setPinned(null);
  }, []);

  const handleNodeClick = useCallback((t: TooltipState) => {
    setPinned(t);
  }, []);

  const dismissPinned = useCallback(() => {
    setPinned(null);
  }, []);

  // Escape key dismisses pinned tooltip
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setPinned(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const folders = useMemo(() => (graphData ? getFolders(graphData) : []), [graphData]);
  const availableModes = useMemo(() => (graphData ? getAvailableModes(graphData) : []), [graphData]);

  const { nodes, edges } = useMemo(() => {
    if (!graphData) return { nodes: [], edges: [] };
    return getGraph(graphData, viewMode, folderFilter || undefined);
  }, [graphData, viewMode, folderFilter]);

  if (!graphData) return <DropZone onLoad={handleLoad} />;

  const activeTooltip = pinned ?? tooltip;

  return (
    <div style={{ display: "flex", height: "100vh", overflow: "hidden" }}>
      <Sidebar
        meta={graphData.meta ?? {}}
        filename={filename}
        viewMode={viewMode}
        availableModes={availableModes}
        onViewMode={handleViewMode}
        folderFilter={folderFilter}
        onFolderFilter={setFolderFilter}
        folders={folders}
        nodeCount={nodes.length}
        edgeCount={edges.length}
        onReset={handleReset}
      />

      {/* canvas */}
      <div ref={canvasRef} style={{ flex: 1, position: "relative", overflow: "hidden" }}>
        {/* info bar */}
        <div style={{
          position: "absolute", bottom: 14, right: 14, zIndex: 10,
          background: "rgba(19,19,30,0.85)", border: "1px solid var(--border)",
          borderRadius: 8, padding: "6px 12px",
          fontSize: 11, color: "var(--text-muted)", fontFamily: "'IBM Plex Mono', monospace",
          backdropFilter: "blur(8px)",
        }}>
          {nodes.length} nodes · {edges.length} edges
          {edges.length > 2500 && <span style={{ color: "var(--c-enum)", marginLeft: 6 }}>· capped at 2500</span>}
        </div>

        <GraphCanvas nodes={nodes} edges={edges} onTooltip={setTooltip} onNodeClick={handleNodeClick} />

        {/* click-away overlay when pinned */}
        {pinned && (
          <div
            onClick={dismissPinned}
            style={{ position: "absolute", inset: 0, zIndex: 40 }}
          />
        )}

        {activeTooltip && canvasRef.current && (
          <Tooltip
            node={activeTooltip.node}
            x={activeTooltip.x}
            y={activeTooltip.y}
            containerWidth={canvasRef.current.clientWidth}
            pinned={!!pinned}
            onClose={dismissPinned}
          />
        )}
      </div>
    </div>
  );
}
