use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── GO PARSER ───────────────────────────────────────────────────────────────

pub fn parse_go(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let import_re = Regex::new(r#"["]([\w./\-]+)["]"#).unwrap();
    let struct_re = Regex::new(r"^type\s+(\w+)\s+struct\s*\{").unwrap();
    let iface_re  = Regex::new(r"^type\s+(\w+)\s+interface\s*\{").unwrap();
    let fn_re     = Regex::new(r"^func\s+(?:\(\w+\s+[*]?(\w+)\)\s+)?(\w+)\s*\(([^)]*)\)").unwrap();
    let entry_re  = Regex::new(r"^func main\(\)").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut in_import_block = false;

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if stripped == "import (" { in_import_block = true; continue; }
        if in_import_block {
            if stripped == ")" { in_import_block = false; continue; }
            if let Some(cap) = import_re.find(stripped) {
                let uri = cap.as_str().trim_matches('"').to_string();
                let kind = if uri.contains('.') { ImportKind::External } else { ImportKind::Stdlib };
                imports.push(Import { uri, kind, alias: None, symbols: vec![] });
            }
            continue;
        }

        if let Some(cap) = struct_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Plain, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = iface_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Interface, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: true, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }

        if let Some(cap) = fn_re.captures(stripped) {
            let receiver = cap.get(1).map(|m| m.as_str().to_string());
            let name = cap[2].to_string();
            let params = cap[3].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            let func = Function { name, return_type: None, params, is_async: false, is_static: receiver.is_none(), is_override: false, annotations: vec![], start_line: line_no };
            if let Some(recv) = receiver {
                if let Some(cls) = classes.iter_mut().rev().find(|c| c.name == recv) {
                    cls.methods.push(func);
                } else { functions.push(func); }
            } else { functions.push(func); }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Go.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: entry_re.is_match(src),
    })
}
