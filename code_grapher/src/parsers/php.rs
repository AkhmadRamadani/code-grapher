use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── PHP PARSER ──────────────────────────────────────────────────────────────

pub fn parse_php(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let use_re    = Regex::new(r"^use\s+([\w\\]+)(?:\s+as\s+(\w+))?;").unwrap();
    let class_re  = Regex::new(r"^(?:abstract\s+)?class\s+(\w+)(?:\s+extends\s+(\w+))?(?:\s+implements\s+([\w\\,\s]+))?").unwrap();
    let iface_re  = Regex::new(r"^interface\s+(\w+)").unwrap();
    let fn_re     = Regex::new(r"(?:public|protected|private|static)?\s*function\s+(\w+)\s*\(([^)]*)\)").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if let Some(cap) = use_re.captures(stripped) {
            let uri = cap[1].to_string();
            let alias = cap.get(2).map(|m| m.as_str().to_string());
            imports.push(Import { uri, kind: ImportKind::External, alias, symbols: vec![] });
            continue;
        }
        if let Some(cap) = class_re.captures(stripped) {
            let name = cap[1].to_string();
            let superclass = cap.get(2).map(|m| m.as_str().to_string());
            classes.push(Class { name, kind: ClassKind::Plain, superclass, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: stripped.starts_with("abstract"), annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = iface_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Interface, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: true, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = fn_re.captures(stripped) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            let func = Function { name, return_type: None, params, is_async: false, is_static: stripped.contains("static"), is_override: false, annotations: vec![], start_line: line_no };
            if let Some(cls) = classes.last_mut() { cls.methods.push(func); } else { functions.push(func); }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Php.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: false,
    })
}
