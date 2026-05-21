use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── RUST PARSER ─────────────────────────────────────────────────────────────

pub fn parse_rust(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let use_re   = Regex::new(r"^use\s+([\w:{}*]+)").unwrap();
    let struct_re = Regex::new(r"^(?:pub(?:\(\w+\))?\s+)?struct\s+(\w+)").unwrap();
    let enum_re  = Regex::new(r"^(?:pub(?:\(\w+\))?\s+)?enum\s+(\w+)").unwrap();
    let trait_re = Regex::new(r"^(?:pub(?:\(\w+\))?\s+)?trait\s+(\w+)").unwrap();
    let impl_re  = Regex::new(r"^impl(?:<[^>]*>)?\s+([\w:]+)(?:\s+for\s+(\w+))?").unwrap();
    let fn_re    = Regex::new(r"^(?:pub(?:\(\w+\))?\s+)?(?:async\s+)?fn\s+(\w+)\s*(?:<[^>]*>)?\s*\(([^)]*)\)(?:\s*->\s*([\w<>&'\s:,\[\]?]+?))?").unwrap();
    let attr_re  = Regex::new(r"^#\[(\w+)").unwrap();
    let entry_re = Regex::new(r"fn main\s*\(").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut pending_attrs: Vec<String> = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if let Some(cap) = use_re.captures(stripped) {
            imports.push(Import { uri: cap[1].to_string(), kind: ImportKind::Unknown, alias: None, symbols: vec![] });
            continue;
        }

        if let Some(cap) = attr_re.captures(stripped) {
            pending_attrs.push(cap[1].to_string());
            continue;
        }

        let anns = std::mem::take(&mut pending_attrs);

        if let Some(cap) = struct_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Plain, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = enum_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Enum, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = trait_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Interface, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: true, annotations: anns, start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(_cap) = impl_re.captures(stripped) {
            continue;
        }

        if let Some(cap) = fn_re.captures(stripped) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            let return_type = cap.get(3).map(|m| m.as_str().trim().to_string());
            let is_async = stripped.contains("async fn");
            let is_pub = stripped.starts_with("pub");
            functions.push(Function { name, return_type, params, is_async, is_static: is_pub, is_override: false, annotations: anns, start_line: line_no });
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Rust.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: entry_re.is_match(src),
    })
}
