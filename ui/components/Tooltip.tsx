"use client";

import type { GraphNode } from "@/lib/types";

const KIND_COLOR: Record<string, string> = {
  file: "#4db8ff", widget: "#b47cff", class: "#3dd68c", enum: "#ffab40",
  abstract: "#ff7eb3", route: "#ff6b6b", function: "#ffd93d",
};

interface Props {
  node: GraphNode;
  x: number;
  y: number;
  containerWidth: number;
  pinned?: boolean;
  onClose?: () => void;
}

export default function Tooltip({ node, x, y, containerWidth, pinned, onClose }: Props) {
  const color = KIND_COLOR[node.kind] ?? "#888";
  const width = 280;
  const left = x + 14 + width > containerWidth ? x - width - 10 : x + 14;

  return (
    <div
      onClick={e => e.stopPropagation()}
      style={{
        position: "absolute",
        left, top: y + 12,
        width,
        background: "var(--surface)",
        border: `1px solid ${pinned ? color : color + "44"}`,
        borderRadius: 8,
        padding: "10px 12px",
        pointerEvents: pinned ? "auto" : "none",
        zIndex: 50,
        fontFamily: "'IBM Plex Mono', monospace",
        maxHeight: pinned ? 500 : 400,
        overflowY: pinned ? "auto" : "hidden",
        boxShadow: pinned ? `0 4px 24px ${color}22` : "none",
      }}
    >
      {/* close button when pinned */}
      {pinned && onClose && (
        <button
          onClick={onClose}
          style={{
            position: "absolute", top: 6, right: 8,
            background: "none", border: "none", color: "var(--text-muted)",
            cursor: "pointer", fontSize: 14, lineHeight: 1, padding: "2px 4px",
          }}
        >
          ✕
        </button>
      )}

      {/* pinned indicator */}
      {pinned && (
        <div style={{ fontSize: 9, color: "var(--text-dim)", marginBottom: 4 }}>
          📌 pinned · click outside or Esc to close
        </div>
      )}

      {/* kind badge */}
      <div style={{ fontSize: 10, color, textTransform: "uppercase", letterSpacing: 1.5, marginBottom: 5 }}>
        {node.kind}
        {node.lang && <span style={{ marginLeft: 8, color: "var(--text-muted)" }}>{node.lang}</span>}
      </div>

      {/* name */}
      <div style={{ fontSize: 12, color: "var(--text)", fontWeight: 500, wordBreak: "break-all", marginBottom: 6 }}>
        {node.label}
      </div>

      {/* file path */}
      {node.file && (
        <div style={{ fontSize: 10, color: "var(--text-muted)", wordBreak: "break-all", lineHeight: 1.6 }}>
          {node.file}
        </div>
      )}

      {/* file stats (for file nodes) */}
      {node.lines !== undefined && (
        <div style={{ fontSize: 10, color, marginTop: 5 }}>
          {node.lines} lines
          {node.classCount !== undefined && node.classCount > 0 && ` · ${node.classCount} classes`}
          {node.functionCount !== undefined && node.functionCount > 0 && ` · ${node.functionCount} fns`}
          {node.routeCount !== undefined && node.routeCount > 0 && ` · ${node.routeCount} routes`}
        </div>
      )}

      {/* superclass / inheritance */}
      {node.superclass && (
        <div style={{ fontSize: 10, color: "var(--text-dim)", marginTop: 6 }}>
          <span style={{ color: "var(--text-muted)" }}>extends</span>{" "}
          <span style={{ color: "#ff7eb3" }}>{node.superclass}</span>
        </div>
      )}

      {/* mixins */}
      {node.mixins && node.mixins.length > 0 && (
        <div style={{ fontSize: 10, color: "var(--text-dim)", marginTop: 3 }}>
          <span style={{ color: "var(--text-muted)" }}>with</span>{" "}
          <span style={{ color: "#ffab40" }}>{node.mixins.join(", ")}</span>
        </div>
      )}

      {/* interfaces */}
      {node.interfaces && node.interfaces.length > 0 && (
        <div style={{ fontSize: 10, color: "var(--text-dim)", marginTop: 3 }}>
          <span style={{ color: "var(--text-muted)" }}>implements</span>{" "}
          <span style={{ color: "#4db8ff" }}>{node.interfaces.join(", ")}</span>
        </div>
      )}

      {/* field count */}
      {node.fieldCount !== undefined && node.fieldCount > 0 && (
        <div style={{ fontSize: 10, color: "var(--text-muted)", marginTop: 5 }}>
          {node.fieldCount} fields
        </div>
      )}

      {/* methods list */}
      {node.methods && node.methods.length > 0 && (
        <div style={{ fontSize: 10, color: "var(--text-muted)", marginTop: 6, lineHeight: 1.7 }}>
          <div style={{ color: "var(--text-dim)", marginBottom: 3 }}>
            {node.methods.length} method{node.methods.length > 1 ? "s" : ""}:
          </div>
          {node.methods.slice(0, pinned ? node.methods.length : 12).map(m => (
            <div key={m} style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", paddingLeft: 6 }}>
              <span style={{ color: "#ffd93d" }}>•</span> {m}()
            </div>
          ))}
          {!pinned && node.methods.length > 12 && (
            <div style={{ color: "var(--text-dim)", paddingLeft: 6, marginTop: 2 }}>
              +{node.methods.length - 12} more · <span style={{ color }}>click to expand</span>
            </div>
          )}
        </div>
      )}

      {/* folder */}
      {node.folder && (
        <div style={{ fontSize: 9, color: "var(--border-hover)", marginTop: 6, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
          📁 {node.folder}
        </div>
      )}
    </div>
  );
}
