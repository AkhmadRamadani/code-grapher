use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── SWIFT PARSER ────────────────────────────────────────────────────────────

pub fn parse_swift(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let import_re = Regex::new(r"^import\s+(\w+)").unwrap();
    let class_re  = Regex::new(r"^(?:public|internal|private|open|final)?\s*class\s+(\w+)(?:\s*:\s*([\w<>,\s]+))?").unwrap();
    let struct_re = Regex::new(r"^(?:public|internal|private)?\s*struct\s+(\w+)").unwrap();
    let proto_re  = Regex::new(r"^(?:public|internal|private)?\s*protocol\s+(\w+)").unwrap();
    let fn_re     = Regex::new(r"^\s*(?:public|internal|private|override)?\s*(?:async\s+)?func\s+(\w+)\s*\(([^)]*)\)").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if let Some(cap) = import_re.captures(stripped) {
            let uri = cap[1].to_string();
            let kind = if ["Foundation","Swift","Combine","SwiftUI","UIKit","AppKit"].contains(&uri.as_str()) { ImportKind::Stdlib } else { ImportKind::External };
            imports.push(Import { uri, kind, alias: None, symbols: vec![] }); continue;
        }
        if let Some(cap) = class_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Plain, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = struct_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Plain, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = proto_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Interface, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: true, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = fn_re.captures(line) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            let func = Function { name, return_type: None, params, is_async: stripped.contains("async "), is_static: false, is_override: stripped.contains("override "), annotations: vec![], start_line: line_no };
            if let Some(cls) = classes.last_mut() { cls.methods.push(func); } else { functions.push(func); }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Swift.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: false,
    })
}
