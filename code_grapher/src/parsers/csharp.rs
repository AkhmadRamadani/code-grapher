use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── C# PARSER ───────────────────────────────────────────────────────────────

pub fn parse_csharp(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let using_re  = Regex::new(r"^using\s+([\w.]+);").unwrap();
    let class_re  = Regex::new(r"(?:public|private|internal|protected)?\s*(?:abstract|static|sealed)?\s*class\s+(\w+)(?:\s*:\s*([\w<>,\s]+))?").unwrap();
    let iface_re  = Regex::new(r"interface\s+(\w+)").unwrap();
    let fn_re     = Regex::new(r"(?:public|private|protected|internal|static|async|virtual|override)?\s+(?:([\w<>\[\]]+)\s+)?(\w+)\s*\(([^)]*)\)").unwrap();
    let ann_re    = Regex::new(r"^\[(\w+)").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut pending_anns: Vec<String> = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if stripped.starts_with("//") { continue; }
        if let Some(cap) = using_re.captures(stripped) {
            let uri = cap[1].to_string();
            let kind = if uri.starts_with("System") || uri.starts_with("Microsoft") { ImportKind::Stdlib } else { ImportKind::External };
            imports.push(Import { uri, kind, alias: None, symbols: vec![] }); continue;
        }
        if let Some(cap) = ann_re.captures(stripped) {
            pending_anns.push(cap[1].to_string()); continue;
        }
        let anns = std::mem::take(&mut pending_anns);

        if let Some(cap) = class_re.captures(stripped) {
            let name = cap[1].to_string();
            let kind = if anns.iter().any(|a| a.contains("Controller")) { ClassKind::Controller } else { ClassKind::Plain };
            classes.push(Class { name, kind, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: stripped.contains("abstract"), annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = iface_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Interface, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: true, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = fn_re.captures(stripped) {
            let name = cap[2].to_string();
            if !["if","for","while","switch","catch","using","new"].contains(&name.as_str()) {
                let params = cap[3].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
                let func = Function { name, return_type: cap.get(1).map(|m| m.as_str().trim().to_string()), params, is_async: stripped.contains("async "), is_static: stripped.contains("static "), is_override: stripped.contains("override "), annotations: anns, start_line: line_no };
                if let Some(cls) = classes.last_mut() { cls.methods.push(func); } else { functions.push(func); }
            }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::CSharp.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: src.contains("static void Main(") || src.contains("static async Task Main("),
    })
}
