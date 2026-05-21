use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

// ─── GRAPH DATA MODEL ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeGraph {
    pub meta: Meta,
    pub files: IndexMap<String, SourceFile>,
    /// file → file import edges
    pub import_edges: Vec<[String; 2]>,
    /// class → class (composition / widget-usage) edges
    pub reference_edges: Vec<[String; 2]>,
    /// class → superclass inheritance edges
    pub inheritance_edges: Vec<[String; 2]>,
    /// caller_symbol → callee_symbol function/method call edges
    pub call_edges: Vec<[String; 2]>,
    /// route pattern → handler symbol edges
    pub route_edges: Vec<RouteEdge>,
    pub symbol_index: IndexMap<String, SymbolEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub root: String,
    pub total_files: usize,
    pub total_lines: usize,
    pub total_classes: usize,
    pub total_functions: usize,
    pub total_routes: usize,
    pub languages: IndexMap<String, usize>,
    pub generated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceFile {
    pub path: String,
    pub rel_path: String,
    pub lang: String,
    pub lines: usize,
    pub imports: Vec<Import>,
    pub exports: Vec<String>,
    pub classes: Vec<Class>,
    pub functions: Vec<Function>,
    pub top_level_vars: Vec<String>,
    pub routes: Vec<Route>,
    pub is_entry_point: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Import {
    pub uri: String,
    pub kind: ImportKind,
    pub alias: Option<String>,
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ImportKind {
    Stdlib,
    External,
    Relative,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    pub kind: ClassKind,
    pub superclass: Option<String>,
    pub mixins: Vec<String>,
    pub interfaces: Vec<String>,
    pub fields: Vec<Field>,
    pub methods: Vec<Function>,
    /// widgets / components referenced inside this class (Dart, JSX, Svelte, …)
    pub references: Vec<String>,
    pub is_abstract: bool,
    pub annotations: Vec<String>,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ClassKind {
    // Dart / Flutter
    StatelessWidget,
    StatefulWidget,
    State,
    InheritedWidget,
    ChangeNotifier,
    Bloc,
    Cubit,
    // General OOP
    Abstract,
    Interface,
    Enum,
    Mixin,
    Extension,
    Repository,
    Service,
    Controller,
    Model,
    Plain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    pub type_name: Option<String>,
    pub is_final: bool,
    pub is_static: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub return_type: Option<String>,
    pub params: Vec<String>,
    pub is_async: bool,
    pub is_static: bool,
    pub is_override: bool,
    pub annotations: Vec<String>,
    pub start_line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route {
    pub framework: String,
    pub pattern: String,
    pub methods: Vec<String>,
    pub handler: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteEdge {
    /// e.g. "GET /api/users"
    pub route_id: String,
    pub framework: String,
    /// The handler symbol (class, function, or "Controller@action")
    pub handler: String,
    pub file: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolEntry {
    pub kind: String,
    pub file: String,
    pub line: usize,
    pub parent: Option<String>,
}
