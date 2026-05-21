use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── RUBY PARSER ─────────────────────────────────────────────────────────────

pub fn parse_ruby(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let require_re = Regex::new(r#"require(?:_relative)?\s+['"]([^'"]+)['"]"#).unwrap();
    let class_re   = Regex::new(r"^class\s+(\w+)(?:\s*<\s*(\w+))?").unwrap();
    let module_re  = Regex::new(r"^module\s+(\w+)").unwrap();
    let def_re     = Regex::new(r"^\s+def\s+(\w+)\s*\(?([^)]*)\)?").unwrap();
    let entry_re   = Regex::new(r"Rails\.application|Sinatra::Application").unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim();

        if let Some(cap) = require_re.captures(stripped) {
            let uri = cap[1].to_string();
            let kind = if uri.starts_with('.') { ImportKind::Relative } else { ImportKind::External };
            imports.push(Import { uri, kind, alias: None, symbols: vec![] });
            continue;
        }
        if let Some(cap) = class_re.captures(stripped) {
            let name = cap[1].to_string();
            let superclass = cap.get(2).map(|m| m.as_str().to_string());
            let kind = if name.ends_with("Controller") { ClassKind::Controller }
                else if name.ends_with("Service") { ClassKind::Service }
                else { ClassKind::Plain };
            classes.push(Class { name, kind, superclass, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = module_re.captures(stripped) {
            classes.push(Class { name: cap[1].to_string(), kind: ClassKind::Mixin, superclass: None, mixins: vec![], interfaces: vec![], fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            continue;
        }
        if let Some(cap) = def_re.captures(line) {
            let name = cap[1].to_string();
            let params = cap[2].split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
            let func = Function { name, return_type: None, params, is_async: false, is_static: false, is_override: false, annotations: vec![], start_line: line_no };
            if let Some(cls) = classes.last_mut() { cls.methods.push(func); } else { functions.push(func); }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Ruby.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes, is_entry_point: entry_re.is_match(src),
    })
}
