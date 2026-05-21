use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── JAVA / KOTLIN PARSER ────────────────────────────────────────────────────

pub fn parse_java_kotlin(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>, lang: Lang) -> Option<SourceFile> {
    let import_re = Regex::new(r"^import\s+([\w.]+)(?:\.\*)?;?").unwrap();
    let class_re  = Regex::new(r"(?:public\s+)?(?:abstract\s+)?(?:class|interface|enum|object|data class)\s+(\w+)(?:\s+(?:extends|:)\s+([\w<>,\s]+?))?(?:\s+(?:implements|,)\s+([\w<>,\s]+?))?(?:\s*\{|$)").unwrap();
    let fn_re     = Regex::new(r"(?:(?:public|private|protected|override|suspend|fun)\s+)+(?:([\w<>]+)\s+)?(\w+)\s*\(([^)]*)\)").unwrap();
    let ann_re    = Regex::new(r"^@(\w+)").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut pending_anns: Vec<String> = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if stripped.starts_with("//") || stripped.starts_with("*") { continue; }

        if let Some(cap) = import_re.captures(stripped) {
            let uri = cap[1].to_string();
            let kind = if uri.starts_with("java.") || uri.starts_with("javax.") || uri.starts_with("kotlin.") { ImportKind::Stdlib } else { ImportKind::External };
            imports.push(Import { uri, kind, alias: None, symbols: vec![] });
            continue;
        }

        if let Some(cap) = ann_re.captures(stripped) {
            pending_anns.push(cap[1].to_string());
            continue;
        }

        let anns = std::mem::take(&mut pending_anns);

        if let Some(cap) = class_re.captures(stripped) {
            let name = cap[1].to_string();
            let superclass = cap.get(2).map(|m| m.as_str().trim().to_string());
            let kind = if anns.iter().any(|a| a == "RestController" || a == "Controller") { ClassKind::Controller }
                else if anns.iter().any(|a| a == "Service" || a == "Component") { ClassKind::Service }
                else if anns.iter().any(|a| a == "Repository") { ClassKind::Repository }
                else { ClassKind::Plain };
            classes.push(Class { name, kind, superclass, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }

        if let Some(cap) = fn_re.captures(stripped) {
            let name = cap[2].to_string();
            if !["if","for","while","switch","catch","try","new"].contains(&name.as_str()) {
                let params = cap[3].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
                let return_type = cap.get(1).map(|m| m.as_str().trim().to_string());
                functions.push(Function { name, return_type, params, is_async: stripped.contains("suspend "), is_static: false, is_override: anns.iter().any(|a| a == "Override" || a == "override"), annotations: anns, start_line: line_no });
            }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: lang.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: false,
    })
}
