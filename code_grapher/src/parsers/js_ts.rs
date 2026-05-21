use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── JS / TS PARSER ──────────────────────────────────────────────────────────

pub fn parse_js_ts(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>, lang: Lang) -> Option<SourceFile> {
    let import_re  = Regex::new(r#"^import\s+(?:type\s+)?(?:\{([^}]+)\}|(\w+))\s+from\s+['"]([^'"]+)['"]"#).unwrap();
    let export_re  = Regex::new(r"^export\s+(?:default\s+)?(?:class|function|const|let|var)\s+(\w+)").unwrap();
    let class_re   = Regex::new(r"^(?:export\s+)?(?:abstract\s+)?class\s+(\w+)(?:\s+extends\s+(\w+))?(?:\s+implements\s+([\w,\s]+))?").unwrap();
    let fn_re      = Regex::new(r"^(?:export\s+)?(?:async\s+)?function\s+(\w+)\s*\(([^)]*)\)").unwrap();
    let arrow_re   = Regex::new(r"^(?:export\s+)?(?:const|let|var)\s+(\w+)\s*=\s*(?:async\s+)?\(([^)]*)\)\s*=>").unwrap();
    let decorator_re = Regex::new(r"^@(\w+)(?:\([^)]*\))?").unwrap();

    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut pending_decorators: Vec<String> = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if let Some(cap) = import_re.captures(stripped) {
            let symbols: Vec<String> = cap.get(1).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_else(|| cap.get(2).map(|m| vec![m.as_str().to_string()]).unwrap_or_default());
            let uri = cap[3].to_string();
            let kind = if uri.starts_with('.') || uri.starts_with("@/") || uri.starts_with("~/") {
                ImportKind::Relative
            } else {
                ImportKind::External
            };
            imports.push(Import { uri, kind, alias: None, symbols });
            continue;
        }

        if let Some(cap) = export_re.captures(stripped) {
            exports.push(cap[1].to_string());
        }

        if let Some(cap) = decorator_re.captures(stripped) {
            pending_decorators.push(cap[1].to_string());
            continue;
        }

        if let Some(cap) = class_re.captures(stripped) {
            let name = cap[1].to_string();
            let superclass = cap.get(2).map(|m| m.as_str().to_string());
            let interfaces: Vec<String> = cap.get(3).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
            let anns = std::mem::take(&mut pending_decorators);
            let kind = if anns.iter().any(|a| a == "Controller" || a == "Resolver") { ClassKind::Controller }
                else if anns.iter().any(|a| a == "Injectable") { ClassKind::Service }
                else { ClassKind::Plain };
            classes.push(Class { name, kind, superclass, mixins: vec![], interfaces, fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }

        pending_decorators.clear();

        if let Some(cap) = fn_re.captures(stripped) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            functions.push(Function { name, return_type: None, params, is_async: stripped.contains("async "), is_static: false, is_override: false, annotations: vec![], start_line: line_no });
        } else if let Some(cap) = arrow_re.captures(stripped) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            functions.push(Function { name, return_type: None, params, is_async: stripped.contains("async "), is_static: false, is_override: false, annotations: vec![], start_line: line_no });
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: lang.as_str().into(), lines: total_lines, imports, exports,
        classes, functions, top_level_vars: vec![], routes, is_entry_point: false,
    })
}
