use regex::Regex;
use std::collections::HashSet;
use std::path::Path;

use crate::lang::Lang;
use crate::models::*;

// ─── DART PARSER ─────────────────────────────────────────────────────────────

struct DartRegex {
    import: Regex,
    export: Regex,
    class_decl: Regex,
    extends_with: Regex,
    field: Regex,
    method: Regex,
    top_fn: Regex,
    top_var: Regex,
    widget_usage: Regex,
    entry_point: Regex,
}

impl DartRegex {
    fn new() -> Self {
        Self {
            import: Regex::new(r#"^import\s+'([^']+)'(?:\s+as\s+(\w+))?(?:\s+show\s+([\w,\s]+))?(?:\s+hide\s+([\w,\s]+))?\s*;"#).unwrap(),
            export: Regex::new(r#"^export\s+'([^']+)'"#).unwrap(),
            class_decl: Regex::new(r"^(?:(abstract)\s+)?(?:class|mixin|enum|extension)\s+(\w+)(?:<[^>]*>)?\s*(.*?)\{?\s*$").unwrap(),
            extends_with: Regex::new(r"(?:extends\s+(\w+))?(?:\s+with\s+([\w\s,]+?))?(?:\s+implements\s+([\w\s,]+?))?\s*\{?\s*$").unwrap(),
            field: Regex::new(r"^(?:(final|late|static)\s+)*(?:([\w<>\[\]?,\s]+?)\s+)?(\w+)\s*[=;]").unwrap(),
            method: Regex::new(r"^(?:(@\w+)\s+)?(?:(static|async|Future|Stream)\s+)*(?:([\w<>\[\]?,\s*]+?)\s+)?(\w+)\s*\(([^)]*)\)\s*(async)?\s*[{=>]").unwrap(),
            top_fn: Regex::new(r"^(?:(Future|Stream|void|int|String|bool|double|dynamic|[\w<>\[\]]+)\s+)?(\w+)\s*\(([^)]*)\)\s*(async)?\s*[{=>]").unwrap(),
            top_var: Regex::new(r"^(?:final|const|var|late|[\w<>\[\]]+)\s+(\w+)\s*[=;]").unwrap(),
            widget_usage: Regex::new(r"\b([A-Z][a-zA-Z0-9]+)\s*[\(\{]").unwrap(),
            entry_point: Regex::new(r"void\s+main\s*\(").unwrap(),
        }
    }
}

fn dart_class_kind(name: &str, superclass: &Option<String>, code: &str) -> ClassKind {
    let sup = superclass.as_deref().unwrap_or("");
    if sup == "StatelessWidget" { return ClassKind::StatelessWidget; }
    if sup == "StatefulWidget" { return ClassKind::StatefulWidget; }
    if sup.starts_with("State<") || sup == "State" { return ClassKind::State; }
    if sup == "InheritedWidget" { return ClassKind::InheritedWidget; }
    if sup == "ChangeNotifier" { return ClassKind::ChangeNotifier; }
    if sup.ends_with("Bloc") || sup.ends_with("BlocBase") { return ClassKind::Bloc; }
    if sup.ends_with("Cubit") { return ClassKind::Cubit; }
    if name.ends_with("Repository") || name.ends_with("Repo") { return ClassKind::Repository; }
    if name.ends_with("Service") { return ClassKind::Service; }
    if code.contains("mixin ") { return ClassKind::Mixin; }
    if code.contains("enum ") { return ClassKind::Enum; }
    if code.contains("extension ") { return ClassKind::Extension; }
    ClassKind::Plain
}

pub fn parse_dart(
    src: &str,
    path: &Path,
    _root: &Path,
    rel_path: &str,
    total_lines: usize,
    routes: Vec<Route>,
) -> Option<SourceFile> {
    let p = DartRegex::new();
    let lines_vec: Vec<&str> = src.lines().collect();
    let is_entry_point = p.entry_point.is_match(src);

    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut top_level_vars = Vec::new();
    let mut in_class: Option<usize> = None;
    let mut brace_depth: i32 = 0;
    let mut class_brace_start: i32 = 0;
    let mut in_block_comment = false;
    let mut prev_override = false;
    let mut paren_depth: i32 = 0;

    for (ln, &line) in lines_vec.iter().enumerate() {
        let line_no = ln + 1;
        let trimmed = line.trim();

        if trimmed.starts_with("/*") { in_block_comment = true; }
        if in_block_comment { if trimmed.contains("*/") { in_block_comment = false; } continue; }
        let code = if let Some(i) = trimmed.find("//") { &trimmed[..i] } else { trimmed }.trim();
        if code.is_empty() { continue; }

        let (open, close, paren_delta) = count_braces_with_parens(line, paren_depth);
        paren_depth += paren_delta;

        // imports
        if code.starts_with("import ") {
            if let Some(cap) = p.import.captures(code) {
                let uri = cap[1].to_string();
                let alias = cap.get(2).map(|m| m.as_str().to_string());
                let symbols = cap.get(3).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
                let kind = if uri.starts_with("dart:") { ImportKind::Stdlib }
                    else if uri.starts_with("package:") { ImportKind::External }
                    else { ImportKind::Relative };
                imports.push(Import { uri, kind, alias, symbols });
            }
            brace_depth += open - close; continue;
        }
        if code.starts_with("export ") {
            if let Some(cap) = p.export.captures(code) { exports.push(cap[1].to_string()); }
            brace_depth += open - close; continue;
        }
        if code == "@override" { prev_override = true; brace_depth += open - close; continue; }

        // class decl
        if brace_depth <= 1 {
            if let Some(cap) = p.class_decl.captures(code) {
                let is_abstract = cap.get(1).is_some();
                let name = cap[2].to_string();
                let rest = cap.get(3).map(|m| m.as_str()).unwrap_or("");
                let (superclass, mixins, interfaces) = parse_dart_hierarchy(rest, &p.extends_with);
                let kind = dart_class_kind(&name, &superclass, code);
                classes.push(Class {
                    name, kind, superclass, mixins, interfaces,
                    fields: Vec::new(), methods: Vec::new(), references: Vec::new(),
                    is_abstract, annotations: Vec::new(), start_line: line_no, end_line: line_no,
                });
                in_class = Some(classes.len() - 1);
                class_brace_start = brace_depth;
                brace_depth += open - close; prev_override = false; continue;
            }
        }

        let prev_depth = brace_depth;
        brace_depth += open - close;

        if let Some(ci) = in_class {
            if brace_depth <= class_brace_start { classes[ci].end_line = line_no; in_class = None; }
        }

        if let Some(ci) = in_class {
            if prev_depth == class_brace_start + 1 {
                if let Some(cap) = p.method.captures(code) {
                    let name = cap.get(4).map(|m| m.as_str().to_string()).unwrap_or_default();
                    if !name.is_empty() && !["if","for","while","switch","return"].contains(&name.as_str()) {
                        let return_type = cap.get(3).map(|m| m.as_str().trim().to_string());
                        let params = cap.get(5).map(|m| m.as_str()).unwrap_or("").split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
                        let is_async = code.contains(" async") || code.ends_with("async");
                        let is_static = code.contains("static ");
                        if name == "build" {
                            let refs = extract_dart_widget_refs(&lines_vec, line_no, &p.widget_usage);
                            classes[ci].references = refs;
                        }
                        classes[ci].methods.push(Function { name, return_type, params, is_async, is_static, is_override: prev_override, annotations: Vec::new(), start_line: line_no });
                    }
                } else if !code.contains('(') && !code.starts_with("return") && !code.starts_with("if") && !code.starts_with("for") {
                    if let Some(cap) = p.field.captures(code) {
                        let modifier = cap.get(1).map(|m| m.as_str()).unwrap_or("");
                        let type_name = cap.get(2).map(|m| m.as_str().trim().to_string());
                        let name = cap[3].to_string();
                        if !name.starts_with(|c: char| c.is_uppercase()) {
                            classes[ci].fields.push(Field { name, type_name, is_final: modifier == "final", is_static: modifier == "static" });
                        }
                    }
                }
            }
        } else if prev_depth == 0 {
            if let Some(cap) = p.top_fn.captures(code) {
                let name = cap.get(2).map(|m| m.as_str().to_string()).unwrap_or_default();
                if !name.is_empty() && name.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false) {
                    let return_type = cap.get(1).map(|m| m.as_str().trim().to_string());
                    let params = cap.get(3).map(|m| m.as_str()).unwrap_or("").split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
                    let is_async = cap.get(4).is_some();
                    functions.push(Function { name, return_type, params, is_async, is_static: false, is_override: false, annotations: Vec::new(), start_line: line_no });
                }
            } else if let Some(cap) = p.top_var.captures(code) {
                top_level_vars.push(cap[1].to_string());
            }
        }
        prev_override = false;
    }

    Some(SourceFile {
        path: path.to_string_lossy().to_string(),
        rel_path: rel_path.to_string(),
        lang: Lang::Dart.as_str().into(),
        lines: total_lines,
        imports, exports, classes, functions, top_level_vars, routes, is_entry_point,
    })
}

fn parse_dart_hierarchy(rest: &str, pat: &Regex) -> (Option<String>, Vec<String>, Vec<String>) {
    if let Some(cap) = pat.captures(rest) {
        let superclass = cap.get(1).map(|m| m.as_str().trim().to_string());
        let mixins = cap.get(2).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
        let interfaces = cap.get(3).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
        (superclass, mixins, interfaces)
    } else { (None, vec![], vec![]) }
}

/// Count `{` and `}` in a line that represent actual code blocks (not named params).
fn count_braces_with_parens(line: &str, mut paren_depth: i32) -> (i32, i32, i32) {
    let mut open = 0i32;
    let mut close = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let mut in_backtick = false;
    let mut prev_backslash = false;
    let initial_paren = paren_depth;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if prev_backslash {
            prev_backslash = false;
            i += 1;
            continue;
        }
        if c == '\\' && (in_single || in_double || in_backtick) {
            prev_backslash = true;
            i += 1;
            continue;
        }
        if c == '\'' && !in_double && !in_backtick {
            in_single = !in_single;
        } else if c == '"' && !in_single && !in_backtick {
            in_double = !in_double;
        } else if c == '`' && !in_single && !in_double {
            in_backtick = !in_backtick;
        } else if !in_single && !in_double && !in_backtick {
            if c == '(' { paren_depth += 1; }
            else if c == ')' { paren_depth -= 1; if paren_depth < 0 { paren_depth = 0; } }
            else if c == '{' {
                if paren_depth == 0 { open += 1; }
            }
            else if c == '}' {
                if paren_depth == 0 { close += 1; }
            }
        }
        i += 1;
    }
    (open, close, paren_depth - initial_paren)
}

fn extract_dart_widget_refs(lines: &[&str], start: usize, pat: &Regex) -> Vec<String> {
    let mut found: HashSet<String> = HashSet::new();
    let mut depth: i32 = 0;
    for line in &lines[start.saturating_sub(1)..] {
        depth += line.chars().filter(|&c| c == '{').count() as i32;
        depth -= line.chars().filter(|&c| c == '}').count() as i32;
        for cap in pat.captures_iter(line) {
            let name = cap[1].to_string();
            if name.len() > 2 && !["Widget","BuildContext","State","Key","Color","Text"].contains(&name.as_str()) {
                found.insert(name);
            }
        }
        if depth <= 0 && start > 1 { break; }
    }
    let mut v: Vec<String> = found.into_iter().collect(); v.sort(); v
}
