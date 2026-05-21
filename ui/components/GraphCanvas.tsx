"use client";

import { useEffect, useRef, useCallback } from "react";
import * as d3 from "d3";
import type { GraphNode, GraphEdge } from "@/lib/types";

const KIND_COLOR: Record<string, string> = {
  file: "#4db8ff",
  widget: "#b47cff",
  class: "#3dd68c",
  enum: "#ffab40",
  abstract: "#ff7eb3",
  route: "#ff6b6b",
  function: "#ffd93d",
  calls: "#00e5ff",
};

const KIND_R: Record<string, number> = {
  file: 6, widget: 5, class: 4, enum: 4, abstract: 5, route: 5, function: 4,
};

interface TooltipData {
  node: GraphNode;
  x: number;
  y: number;
}

interface Props {
  nodes: GraphNode[];
  edges: GraphEdge[];
  onTooltip: (t: TooltipData | null) => void;
  onNodeClick?: (t: TooltipData) => void;
}

export default function GraphCanvas({ nodes, edges, onTooltip, onNodeClick }: Props) {
  const svgRef = useRef<SVGSVGElement>(null);
  const simRef = useRef<d3.Simulation<GraphNode, GraphEdge> | null>(null);
  const containerRef = useRef<SVGGElement | null>(null);

  const draw = useCallback(() => {
    if (!svgRef.current) return;
    if (simRef.current) { simRef.current.stop(); simRef.current = null; }

    const svg = svgRef.current;
    const W = svg.clientWidth || window.innerWidth - 280;
    const H = svg.clientHeight || window.innerHeight;

    d3.select(svg).selectAll("*").remove();

    const defs = d3.select(svg).append("defs");
    Object.entries(KIND_COLOR).forEach(([kind, color]) => {
      defs.append("marker")
        .attr("id", `arr-${kind}`).attr("markerWidth", 6).attr("markerHeight", 6)
        .attr("refX", 15).attr("refY", 3).attr("orient", "auto")
        .append("path").attr("d", "M0,0 L0,6 L6,3 z").attr("fill", color).attr("opacity", 0.4);
    });

    const root = d3.select(svg).append("g");
    containerRef.current = root.node();

    const zoom = d3.zoom<SVGSVGElement, unknown>()
      .scaleExtent([0.02, 8])
      .on("zoom", (ev) => root.attr("transform", ev.transform.toString()));
    d3.select(svg).call(zoom);

    const MAX_EDGES = 2500;
    const cloned: GraphNode[] = nodes.map(n => ({ ...n }));
    const byId = new Map(cloned.map(n => [n.id, n]));

    const resolved = edges.slice(0, MAX_EDGES)
      .map(e => ({
        ...e,
        source: byId.get(typeof e.source === "string" ? e.source : (e.source as GraphNode).id) as GraphNode,
        target: byId.get(typeof e.target === "string" ? e.target : (e.target as GraphNode).id) as GraphNode,
      }))
      .filter(e => e.source && e.target);

    const linkEls = root.append("g").selectAll<SVGLineElement, typeof resolved[0]>("line")
      .data(resolved).join("line")
      .attr("stroke", d => KIND_COLOR[(d.source as GraphNode).kind] ?? "#888")
      .attr("stroke-opacity", 0.18)
      .attr("stroke-width", 0.8)
      .attr("marker-end", d => `url(#arr-${(d.source as GraphNode).kind})`);

    const nodeEls = root.append("g")
      .selectAll<SVGGElement, GraphNode>("g")
      .data(cloned, d => d.id)
      .join("g")
      .attr("cursor", "pointer");

    nodeEls.append("circle")
      .attr("r", d => KIND_R[d.kind] ?? 5)
      .attr("fill", d => KIND_COLOR[d.kind] ?? "#888")
      .attr("fill-opacity", 0.85)
      .attr("stroke", d => KIND_COLOR[d.kind] ?? "#888")
      .attr("stroke-width", 1)
      .attr("stroke-opacity", 0.4);

    nodeEls
      .on("mouseenter", function (event, d) {
        d3.select(this).select("circle")
          .attr("r", (KIND_R[d.kind] ?? 5) * 2)
          .attr("fill-opacity", 1)
          .attr("stroke-opacity", 0.9);
        const rect = svgRef.current!.getBoundingClientRect();
        onTooltip({ node: d, x: event.clientX - rect.left, y: event.clientY - rect.top });
      })
      .on("mousemove", function (event, d) {
        const rect = svgRef.current!.getBoundingClientRect();
        onTooltip({ node: d, x: event.clientX - rect.left, y: event.clientY - rect.top });
      })
      .on("mouseleave", function (_event, d) {
        d3.select(this).select("circle")
          .attr("r", KIND_R[d.kind] ?? 5)
          .attr("fill-opacity", 0.85)
          .attr("stroke-opacity", 0.4);
        onTooltip(null);
      })
      .on("click", function (event, d) {
        event.stopPropagation();
        const rect = svgRef.current!.getBoundingClientRect();
        if (onNodeClick) onNodeClick({ node: d, x: event.clientX - rect.left, y: event.clientY - rect.top });
      });

    const drag = d3.drag<SVGGElement, GraphNode>()
      .on("start", (ev, d) => { if (!ev.active) sim.alphaTarget(0.3).restart(); d.fx = d.x; d.fy = d.y; })
      .on("drag", (ev, d) => { d.fx = ev.x; d.fy = ev.y; })
      .on("end", (ev, d) => { if (!ev.active) sim.alphaTarget(0); d.fx = null; d.fy = null; });
    nodeEls.call(drag as unknown as (sel: d3.Selection<SVGGElement, GraphNode, SVGGElement, unknown>) => void);

    const sim = d3.forceSimulation<GraphNode>(cloned)
      .force("link", d3.forceLink<GraphNode, typeof resolved[0]>(resolved)
        .id(d => d.id).distance(55).strength(0.3))
      .force("charge", d3.forceManyBody().strength(-90).distanceMax(200))
      .force("center", d3.forceCenter(W / 2, H / 2).strength(0.05))
      .force("col", d3.forceCollide(11))
      .alphaDecay(0.022)
      .velocityDecay(0.4);

    simRef.current = sim;

    sim.on("tick", () => {
      linkEls
        .attr("x1", d => (d.source as GraphNode).x ?? 0)
        .attr("y1", d => (d.source as GraphNode).y ?? 0)
        .attr("x2", d => (d.target as GraphNode).x ?? 0)
        .attr("y2", d => (d.target as GraphNode).y ?? 0);
      nodeEls.attr("transform", d => `translate(${d.x ?? 0},${d.y ?? 0})`);
    });
  }, [nodes, edges, onTooltip, onNodeClick]);

  useEffect(() => { draw(); return () => { simRef.current?.stop(); }; }, [draw]);

  return (
    <svg
      ref={svgRef}
      style={{ width: "100%", height: "100%", display: "block" }}
    />
  );
}
