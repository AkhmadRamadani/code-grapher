import type { RawGraphData, GraphNode, GraphEdge, ViewMode } from "./types";

export function folderOf(path: string): string {
  const parts = path.split("/");
  return parts.length > 1 ? parts.slice(0, -1).join("/") : "root";
}

export function getFolders(data: RawGraphData): string[] {
  const set = new Set<string>();
  for (const file of Object.values(data.files ?? {})) {
    const parts = (file.rel_path ?? "").split("/");
    for (let i = 1; i < parts.length; i++) {
      set.add(parts.slice(0, i).join("/"));
    }
  }
  return Array.from(set).sort();
}

/**
 * Detect available view modes based on the data shape.
 */
export function getAvailableModes(data: RawGraphData): ViewMode[] {
  const modes: ViewMode[] = [];
  if (data.files && Object.keys(data.files).length > 0) modes.push("files");
  // Legacy flutter widgets
  if (data.widgets && Object.keys(data.widgets).length > 0) modes.push("widgets");
  // Classes: from symbol_index, legacy classes key, or extracted from files
  if (
    (data.classes && Object.keys(data.classes).length > 0) ||
    (data.symbol_index && Object.keys(data.symbol_index).length > 0) ||
    hasClassesInFiles(data)
  ) {
    modes.push("classes");
  }
  // Routes
  if (
    (data.route_edges && data.route_edges.length > 0) ||
    hasRoutesInFiles(data)
  ) {
    modes.push("routes");
  }
  // Call graph
  if (
    (data.call_edges && data.call_edges.length > 0) ||
    hasCallableSymbols(data)
  ) {
    modes.push("calls");
  }
  return modes;
}

function hasClassesInFiles(data: RawGraphData): boolean {
  for (const file of Object.values(data.files ?? {})) {
    if (file.classes && file.classes.length > 0) return true;
  }
  return false;
}

function hasRoutesInFiles(data: RawGraphData): boolean {
  for (const file of Object.values(data.files ?? {})) {
    if (file.routes && file.routes.length > 0) return true;
  }
  return false;
}

function hasCallableSymbols(data: RawGraphData): boolean {
  // Has call edges or has functions in files that could form a call graph
  for (const file of Object.values(data.files ?? {})) {
    if (file.functions && file.functions.length > 0) return true;
  }
  return false;
}

// ─── File Graph ───

export function buildFileGraph(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const files = data.files ?? {};
  const fileSet = new Set(Object.keys(files));

  for (const [key, file] of Object.entries(files)) {
    const folder = folderOf(file.rel_path ?? key);
    if (folderFilter && !folder.startsWith(folderFilter)) continue;
    nodes.push({
      id: key,
      label: (file.rel_path ?? key).split("/").pop() ?? key,
      kind: "file",
      file: file.rel_path,
      lines: file.lines,
      lang: file.lang,
      classCount: (file.classes ?? []).length,
      functionCount: (file.functions ?? []).length,
      routeCount: (file.routes ?? []).length,
      folder,
    });

    // Build edges from imports
    for (const imp of file.imports ?? []) {
      // Legacy flutter: package/relative imports
      if (imp.kind === "package") {
        const norm = imp.uri.replace(/^package:[^/]+\//, "lib/");
        if (fileSet.has(norm)) {
          const targetFolder = folderOf(files[norm]?.rel_path ?? norm);
          if (!folderFilter || targetFolder.startsWith(folderFilter)) {
            edges.push({ source: key, target: norm, kind: "import" });
          }
        }
      }
      // Relative imports (includes @/ and ~/ aliases, and ./.. paths)
      if (imp.kind === "relative") {
        const resolved = resolveRelativeImport(imp.uri, key, fileSet);
        if (resolved && resolved !== key) {
          const targetFolder = folderOf(files[resolved]?.rel_path ?? resolved);
          if (!folderFilter || targetFolder.startsWith(folderFilter)) {
            edges.push({ source: key, target: resolved, kind: "import" });
          }
        }
      }
      // New agnostic format: try to match import URI to a file path
      if (imp.kind === "external" || imp.kind === "stdlib") {
        const resolved = resolveImportToFile(imp.uri, fileSet);
        if (resolved && resolved !== key) {
          const targetFolder = folderOf(files[resolved]?.rel_path ?? resolved);
          if (!folderFilter || targetFolder.startsWith(folderFilter)) {
            edges.push({ source: key, target: resolved, kind: "import" });
          }
        }
      }
    }
  }
  return { nodes, edges };
}

/**
 * Try to resolve a namespace-style import URI to a file key.
 * Handles:
 * - Dart package: URIs (package:app/core/helper.dart -> lib/core/helper.dart)
 * - PSR-4 PHP (App\Http\Controllers\Controller -> app/Http/Controllers/Controller.php)
 * - Direct path matches
 */
function resolveImportToFile(uri: string, fileSet: Set<string>): string | null {
  // Direct match
  if (fileSet.has(uri)) return uri;

  // Dart package: URI -> lib/ path
  // e.g. package:app/core/helper/apphelpers.dart -> lib/core/helper/apphelpers.dart
  if (uri.startsWith("package:")) {
    const withoutPackage = uri.replace(/^package:[^/]+\//, "lib/");
    if (fileSet.has(withoutPackage)) return withoutPackage;
  }

  // PSR-4 style: App\Http\Controllers\Controller -> app/Http/Controllers/Controller.php
  if (uri.includes("\\")) {
    const psr4 = uri
      .replace(/^App\\/, "app/")
      .replace(/\\/g, "/");

    // Try with .php extension
    if (fileSet.has(psr4 + ".php")) return psr4 + ".php";
    if (fileSet.has(psr4)) return psr4;

    // Try lowercase first segment
    const lcFirst = psr4.charAt(0).toLowerCase() + psr4.slice(1);
    if (fileSet.has(lcFirst + ".php")) return lcFirst + ".php";
    if (fileSet.has(lcFirst)) return lcFirst;
  }

  return null;
}

/**
 * Resolve a relative import (including @/ and ~/ aliases) to a file key.
 */
function resolveRelativeImport(uri: string, fromFile: string, fileSet: Set<string>): string | null {
  let resolved: string;

  if (uri.startsWith("@/") || uri.startsWith("~/")) {
    // Path alias: @/lib/types -> lib/types
    resolved = uri.slice(2);
  } else {
    // Regular relative path: resolve against the importing file's directory
    const dir = fromFile.split("/").slice(0, -1).join("/");
    const joined = dir ? `${dir}/${uri}` : uri;
    // Normalize: resolve .. and .
    const parts: string[] = [];
    for (const seg of joined.split("/")) {
      if (seg === "." || seg === "") continue;
      if (seg === "..") { parts.pop(); }
      else { parts.push(seg); }
    }
    resolved = parts.join("/");
  }

  // Direct match
  if (fileSet.has(resolved)) return resolved;

  // Try extensions
  const exts = ["ts", "tsx", "js", "jsx", "mjs", "dart", "py", "rs", "go", "php", "rb", "cs", "swift", "java", "kt"];
  for (const ext of exts) {
    if (fileSet.has(`${resolved}.${ext}`)) return `${resolved}.${ext}`;
  }
  // Try index files
  for (const ext of ["ts", "tsx", "js", "jsx"]) {
    if (fileSet.has(`${resolved}/index.${ext}`)) return `${resolved}/index.${ext}`;
  }

  return null;
}

// ─── Widget Graph (legacy Flutter) ───

export function buildWidgetGraph(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];

  for (const [name, w] of Object.entries(data.widgets ?? {})) {
    const folder = folderOf(w.file ?? "");
    if (folderFilter && !folder.startsWith(folderFilter)) continue;
    const kind: GraphNode["kind"] =
      w.kind === "StatelessWidget" || w.kind === "StatefulWidget" ? "widget" :
        w.kind === "Enum" ? "enum" : "class";
    nodes.push({ id: name, label: name, kind, file: w.file, folder });
    if (w.class && (data.widgets ?? {})[w.class]) {
      edges.push({ source: name, target: w.class, kind: "extends" });
    }
  }
  return { nodes, edges };
}

// ─── Class / Inheritance Graph ───

export function buildClassGraph(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];

  // If we have the new symbol_index + inheritance_edges, use those
  if (data.symbol_index && Object.keys(data.symbol_index).length > 0) {
    return buildClassGraphFromSymbolIndex(data, folderFilter);
  }

  // If we have legacy classes key
  if (data.classes && Object.keys(data.classes).length > 0) {
    return buildClassGraphLegacy(data, folderFilter);
  }

  // Extract from files
  return buildClassGraphFromFiles(data, folderFilter);
}

function buildClassGraphFromSymbolIndex(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const nodeSet = new Set<string>();

  // Only include top-level class symbols (not methods)
  for (const [name, entry] of Object.entries(data.symbol_index ?? {})) {
    if (name.includes("::")) continue; // skip methods
    if (entry.kind !== "Plain" && entry.kind !== "function") continue;

    const folder = folderOf(entry.file ?? "");
    if (folderFilter && !folder.startsWith(folderFilter)) continue;

    const kind: GraphNode["kind"] =
      entry.kind === "function" ? "function" : "class";

    // Collect methods for this class
    const methods: string[] = [];
    for (const [mName, mEntry] of Object.entries(data.symbol_index ?? {})) {
      if (mEntry.parent === name && mName.startsWith(name + "::")) {
        methods.push(mName.replace(name + "::", ""));
      }
    }

    nodes.push({
      id: name,
      label: name,
      kind,
      file: entry.file,
      folder,
      methods,
    });
    nodeSet.add(name);
  }

  // Add inheritance edges
  for (const edge of data.inheritance_edges ?? []) {
    const child = Array.isArray(edge) ? edge[0] : (edge as unknown as [string, string])[0];
    const parent = Array.isArray(edge) ? edge[1] : (edge as unknown as [string, string])[1];
    if (nodeSet.has(child) && nodeSet.has(parent)) {
      edges.push({ source: child, target: parent, kind: "extends" });
    }
  }

  return { nodes, edges };
}

function buildClassGraphLegacy(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const allClasses = new Set(Object.keys(data.classes ?? {}));

  for (const [name, c] of Object.entries(data.classes ?? {})) {
    const folder = folderOf(c.file ?? "");
    if (folderFilter && !folder.startsWith(folderFilter)) continue;
    const kind: GraphNode["kind"] =
      c.kind === "StatelessWidget" || c.kind === "StatefulWidget" ? "widget" :
        c.kind === "Enum" ? "enum" :
          c.kind === "abstract" ? "abstract" : "class";
    nodes.push({ id: name, label: name, kind, file: c.file, folder });
    if (c.class && allClasses.has(c.class)) {
      edges.push({ source: name, target: c.class, kind: "extends" });
    }
  }
  return { nodes, edges };
}

function buildClassGraphFromFiles(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const classMap = new Map<string, { file: string; cls: { kind: string; superclass?: string | null; is_abstract?: boolean; methods?: { name: string }[] } }>();

  for (const [key, file] of Object.entries(data.files ?? {})) {
    const folder = folderOf(file.rel_path ?? key);
    if (folderFilter && !folder.startsWith(folderFilter)) continue;
    for (const cls of file.classes ?? []) {
      classMap.set(cls.name, { file: file.rel_path ?? key, cls });
    }
  }

  for (const [name, { file, cls }] of classMap) {
    const kind: GraphNode["kind"] = cls.is_abstract ? "abstract" : "class";
    const methods = (cls.methods ?? []).map(m => m.name);
    nodes.push({
      id: name,
      label: name,
      kind,
      file,
      folder: folderOf(file),
      methods,
      superclass: cls.superclass ?? undefined,
      mixins: (cls as unknown as { mixins?: string[] }).mixins,
      interfaces: (cls as unknown as { interfaces?: string[] }).interfaces,
      fieldCount: (cls as unknown as { fields?: unknown[] }).fields?.length,
    });
  }

  // Inheritance edges from file class data
  for (const [name, { cls }] of classMap) {
    if (cls.superclass && classMap.has(cls.superclass)) {
      edges.push({ source: name, target: cls.superclass, kind: "extends" });
    }
  }

  // Also use inheritance_edges if available
  const nodeSet = new Set(classMap.keys());
  for (const edge of data.inheritance_edges ?? []) {
    const child = Array.isArray(edge) ? edge[0] : (edge as unknown as [string, string])[0];
    const parent = Array.isArray(edge) ? edge[1] : (edge as unknown as [string, string])[1];
    if (nodeSet.has(child) && nodeSet.has(parent)) {
      // Avoid duplicates
      const exists = edges.some(e =>
        (typeof e.source === "string" ? e.source : e.source.id) === child &&
        (typeof e.target === "string" ? e.target : e.target.id) === parent &&
        e.kind === "extends"
      );
      if (!exists) {
        edges.push({ source: child, target: parent, kind: "extends" });
      }
    }
  }

  return { nodes, edges };
}

// ─── Route Graph ───

export function buildRouteGraph(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const nodeSet = new Set<string>();

  // Collect routes from route_edges or from files
  const routes: { id: string; handler: string; file: string; methods: string[]; pattern: string }[] = [];

  if (data.route_edges && data.route_edges.length > 0) {
    for (const re of data.route_edges) {
      const folder = folderOf(re.file);
      if (folderFilter && !folder.startsWith(folderFilter)) continue;
      routes.push({
        id: re.route_id,
        handler: re.handler,
        file: re.file,
        methods: re.route_id.split(" ")[0] ? [re.route_id.split(" ")[0]] : [],
        pattern: re.route_id.split(" ").slice(1).join(" "),
      });
    }
  } else {
    // Extract from files
    for (const [key, file] of Object.entries(data.files ?? {})) {
      const folder = folderOf(file.rel_path ?? key);
      if (folderFilter && !folder.startsWith(folderFilter)) continue;
      for (const route of file.routes ?? []) {
        routes.push({
          id: `${(route.methods ?? ["?"]).join(",")} ${route.pattern}`,
          handler: route.handler ?? "unknown",
          file: file.rel_path ?? key,
          methods: route.methods ?? [],
          pattern: route.pattern,
        });
      }
    }
  }

  // Create route nodes and handler nodes
  for (const route of routes) {
    const routeId = route.id;
    if (!nodeSet.has(routeId)) {
      nodes.push({
        id: routeId,
        label: `${route.methods.join(",")} ${route.pattern}`,
        kind: "route",
        file: route.file,
        folder: folderOf(route.file),
      });
      nodeSet.add(routeId);
    }

    // Handler node (controller@method)
    const handlerId = route.handler;
    if (handlerId && handlerId !== "fn") {
      if (!nodeSet.has(handlerId)) {
        nodes.push({
          id: handlerId,
          label: handlerId,
          kind: "function",
          file: route.file,
          folder: folderOf(route.file),
        });
        nodeSet.add(handlerId);
      }
      edges.push({ source: routeId, target: handlerId, kind: "route" });
    }
  }

  return { nodes, edges };
}

// ─── Call Graph ───

export function buildCallGraph(data: RawGraphData, folderFilter?: string) {
  const nodes: GraphNode[] = [];
  const edges: GraphEdge[] = [];
  const nodeSet = new Set<string>();

  // Build nodes from symbol_index (functions and methods)
  if (data.symbol_index) {
    for (const [name, entry] of Object.entries(data.symbol_index)) {
      if (entry.kind === "function" || entry.kind === "method") {
        const folder = folderOf(entry.file ?? "");
        if (folderFilter && !folder.startsWith(folderFilter)) continue;
        const label = name.includes("::") ? name.split("::").pop()! : name;
        nodes.push({
          id: name,
          label,
          kind: "function",
          file: entry.file,
          folder,
        });
        nodeSet.add(name);
      }
    }
  }

  // Fallback: extract functions from files if no symbol_index
  if (nodes.length === 0) {
    for (const [key, file] of Object.entries(data.files ?? {})) {
      const folder = folderOf(file.rel_path ?? key);
      if (folderFilter && !folder.startsWith(folderFilter)) continue;
      for (const func of file.functions ?? []) {
        if (!nodeSet.has(func.name)) {
          nodes.push({
            id: func.name,
            label: func.name,
            kind: "function",
            file: file.rel_path ?? key,
            folder,
          });
          nodeSet.add(func.name);
        }
      }
      for (const cls of file.classes ?? []) {
        for (const method of cls.methods ?? []) {
          const fullName = `${cls.name}::${method.name}`;
          if (!nodeSet.has(fullName)) {
            nodes.push({
              id: fullName,
              label: method.name,
              kind: "function",
              file: file.rel_path ?? key,
              folder,
            });
            nodeSet.add(fullName);
          }
        }
      }
    }
  }

  // Build edges from call_edges
  for (const edge of data.call_edges ?? []) {
    const [caller, callee] = Array.isArray(edge) ? edge : [edge[0], edge[1]];
    if (nodeSet.has(caller) && nodeSet.has(callee)) {
      edges.push({ source: caller, target: callee, kind: "calls" });
    }
  }

  return { nodes, edges };
}

// ─── Main entry ───

export function getGraph(data: RawGraphData, mode: ViewMode, folderFilter?: string) {
  if (mode === "files") return buildFileGraph(data, folderFilter);
  if (mode === "widgets") return buildWidgetGraph(data, folderFilter);
  if (mode === "routes") return buildRouteGraph(data, folderFilter);
  if (mode === "calls") return buildCallGraph(data, folderFilter);
  return buildClassGraph(data, folderFilter);
}
