// ─── Agnostic / new format types ───

export interface ImportEntry {
  uri: string;
  kind: string; // "external", "relative", "dart", "flutter", "package", etc.
  alias?: string | null;
  symbols?: string[];
}

export interface MethodEntry {
  name: string;
  return_type?: string | null;
  params?: string[];
  is_async?: boolean;
  is_static?: boolean;
  is_override?: boolean;
  annotations?: string[];
  start_line?: number;
}

export interface ClassEntry {
  name: string;
  kind: string;
  superclass?: string | null;
  mixins?: string[];
  interfaces?: string[];
  fields?: unknown[];
  methods?: MethodEntry[];
  references?: unknown[];
  is_abstract?: boolean;
  annotations?: string[];
  start_line?: number;
  end_line?: number;
}

export interface FunctionEntry {
  name: string;
  return_type?: string | null;
  params?: string[];
  is_async?: boolean;
  is_static?: boolean;
  start_line?: number;
}

export interface RouteEntry {
  framework?: string;
  pattern: string;
  methods?: string[];
  handler?: string;
  line?: number;
}

export interface FileEntry {
  path?: string;
  rel_path: string;
  lang?: string;
  lines: number;
  imports: ImportEntry[];
  exports?: unknown[];
  classes: ClassEntry[];
  functions?: FunctionEntry[];
  top_level_vars?: unknown[];
  routes?: RouteEntry[];
  is_entry_point?: boolean;
}

export interface SymbolIndexEntry {
  kind: string;
  file: string;
  line: number;
  parent?: string | null;
}

export interface InheritanceEdge {
  0: string; // child
  1: string; // parent
}

export interface RouteEdge {
  route_id: string;
  framework: string;
  handler: string;
  file: string;
  line: number;
}

export interface GraphMeta {
  root?: string;
  // new format
  total_files?: number;
  total_lines?: number;
  total_classes?: number;
  total_functions?: number;
  total_routes?: number;
  languages?: Record<string, number>;
  generated_at?: string;
  // legacy flutter format
  dart_files?: number;
  total_widgets?: number;
}

export interface WidgetInfo {
  kind: string;
  file: string;
  line: number;
  class: string | null;
}

export interface ClassInfo {
  kind: string;
  file: string;
  line: number;
  class: string | null;
}

export interface RawGraphData {
  meta?: GraphMeta;
  files?: Record<string, FileEntry>;
  // new format
  symbol_index?: Record<string, SymbolIndexEntry>;
  inheritance_edges?: InheritanceEdge[] | [string, string][];
  call_edges?: [string, string][];
  route_edges?: RouteEdge[];
  import_edges?: unknown[];
  reference_edges?: unknown[];
  // legacy flutter format
  classes?: Record<string, ClassInfo>;
  widgets?: Record<string, WidgetInfo>;
}

export type NodeKind = "file" | "widget" | "class" | "enum" | "abstract" | "route" | "function";
export type ViewMode = "files" | "widgets" | "classes" | "routes" | "calls";

export interface GraphNode {
  id: string;
  label: string;
  kind: NodeKind;
  file?: string;
  lines?: number;
  classCount?: number;
  functionCount?: number;
  routeCount?: number;
  lang?: string;
  folder?: string;
  methods?: string[];
  superclass?: string;
  mixins?: string[];
  interfaces?: string[];
  fieldCount?: number;
  // d3 simulation
  x?: number;
  y?: number;
  vx?: number;
  vy?: number;
  fx?: number | null;
  fy?: number | null;
}

export interface GraphEdge {
  source: string | GraphNode;
  target: string | GraphNode;
  kind: "import" | "extends" | "uses" | "route" | "calls";
}
