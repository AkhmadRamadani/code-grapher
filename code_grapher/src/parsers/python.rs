use regex::Regex;

use crate::lang::Lang;
use crate::models::*;

// ─── PYTHON PARSER ────────────────────────────────────────────────────────────

pub fn parse_python(src: &str, rel_path: &str, total_lines: usize, routes: Vec<Route>) -> Option<SourceFile> {
    let import_re = Regex::new(r"^(?:from\s+([\w.]+)\s+import\s+([\w,\s*]+)|import\s+([\w.,\s]+))").unwrap();
    let class_re  = Regex::new(r"^class\s+(\w+)\s*(?:\((.*?)\))?:").unwrap();
    let def_re    = Regex::new(r"^(    |\t)?(?:async\s+)?def\s+(\w+)\s*\(([^)]*)\)").unwrap();
    let entry_re  = Regex::new(r#"if\s+__name__\s*==\s*['"]__main__['"]\s*:"#).unwrap();

    let mut imports = Vec::new();
    let mut classes: Vec<Class> = Vec::new();
    let mut functions = Vec::new();
    let mut in_class: Option<usize> = None;
    let mut class_indent: usize = 0;

    for (ln, line) in src.lines().enumerate() {
        let line_no = ln + 1;
        let stripped = line.trim_start();
        let indent = line.len() - stripped.len();

        if let Some(cap) = import_re.captures(stripped) {
            if let Some(m) = cap.get(1) {
                let uri = m.as_str().to_string();
                let symbols: Vec<String> = cap.get(2).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).collect()).unwrap_or_default();
                let kind = if ["os","sys","re","json","math","time","datetime","collections","pathlib","typing","abc","io"].contains(&uri.as_str()) {
                    ImportKind::Stdlib } else { ImportKind::External };
                imports.push(Import { uri, kind, alias: None, symbols });
            } else if let Some(m) = cap.get(3) {
                for name in m.as_str().split(',') {
                    let name = name.trim().to_string();
                    if !name.is_empty() {
                        imports.push(Import { uri: name, kind: ImportKind::Unknown, alias: None, symbols: Vec::new() });
                    }
                }
            }
            continue;
        }

        if let Some(cap) = class_re.captures(stripped) {
            if in_class.is_some() && indent <= class_indent {
                in_class = None;
            }
            let name = cap[1].to_string();
            let bases: Vec<String> = cap.get(2).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
            let superclass = bases.first().cloned();
            let kind = if name.ends_with("View") || name.ends_with("ViewSet") { ClassKind::Controller }
                else if name.ends_with("Serializer") { ClassKind::Model }
                else if name.ends_with("Service") { ClassKind::Service }
                else { ClassKind::Plain };
            classes.push(Class { name, kind, superclass, mixins: vec![], interfaces: bases, fields: vec![], methods: vec![], references: vec![], is_abstract: false, annotations: vec![], start_line: line_no, end_line: line_no });
            in_class = Some(classes.len() - 1);
            class_indent = indent;
            continue;
        }

        if let Some(cap) = def_re.captures(line) {
            let is_method = cap.get(1).is_some();
            let name = cap[2].to_string();
            let params: Vec<String> = cap.get(3).map(|m| m.as_str().split(',').map(|s| s.trim().to_string()).filter(|p| !p.is_empty() && p != "self").collect()).unwrap_or_default();
            let is_async = line.contains("async def");
            let func = Function { name, return_type: None, params, is_async, is_static: false, is_override: false, annotations: vec![], start_line: line_no };
            if is_method {
                if let Some(ci) = in_class { classes[ci].methods.push(func); } else { functions.push(func); }
            } else {
                in_class = None;
                functions.push(func);
            }
        }
    }

    Some(SourceFile {
        path: rel_path.to_string(), rel_path: rel_path.to_string(),
        lang: Lang::Python.as_str().into(), lines: total_lines, imports, exports: vec![],
        classes, functions, top_level_vars: vec![], routes,
        is_entry_point: entry_re.is_match(src),
    })
}
