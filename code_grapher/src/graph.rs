use indexmap::IndexMap;
use rayon::prelude::*;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use walkdir::WalkDir;

use crate::lang::Lang;
use crate::models::*;
use crate::parsers::parse_source_file;
use crate::routes::RoutePatterns;

// ─── GRAPH BUILDER ───────────────────────────────────────────────────────────

pub(crate) fn normalize_path(p: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg { "." => {} ".." => { parts.pop(); } s => parts.push(s) }
    }
    parts.join("/")
}

pub fn build_graph(root: &Path, excludes: &HashSet<String>, lang_filter: &HashSet<Lang>) -> CodeGraph {
    let rp = Arc::new(RoutePatterns::new());

    // Collect all matching source files
    let source_files: Vec<(PathBuf, Lang)> = WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| {
            let p = e.path();
            for component in p.components() {
                let name = component.as_os_str().to_string_lossy();
                if name.starts_with('.') && name != "." && name != ".." {
                    return false;
                }
            }
            for exc in excludes {
                if p.components().any(|c| c.as_os_str().to_string_lossy() == exc.as_str()) { return false; }
            }
            let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
            if let Some(lang) = Lang::from_extension(ext) {
                lang_filter.is_empty() || lang_filter.contains(&lang)
            } else { false }
        })
        .map(|e| {
            let ext = e.path().extension().and_then(|s| s.to_str()).unwrap_or("");
            let lang = Lang::from_extension(ext).unwrap();
            (e.path().to_path_buf(), lang)
        })
        .collect();

    let results: Arc<Mutex<Vec<SourceFile>>> = Arc::new(Mutex::new(Vec::new()));
    source_files.par_iter().for_each(|(path, lang)| {
        if let Some(sf) = parse_source_file(path, root, *lang, Arc::clone(&rp)) {
            results.lock().unwrap().push(sf);
        }
    });

    let mut files_vec = Arc::try_unwrap(results).unwrap().into_inner().unwrap();
    files_vec.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));

    let mut files: IndexMap<String, SourceFile> = IndexMap::new();
    for sf in files_vec { files.insert(sf.rel_path.clone(), sf); }

    // ── Import edges ────────────────────────────────────────────────────────
    let paths: HashSet<String> = files.keys().cloned().collect();
    let mut import_edges: Vec<[String; 2]> = Vec::new();
    for (rel, sf) in &files {
        for imp in &sf.imports {
            if imp.kind == ImportKind::Relative {
                let resolved_uri = if imp.uri.starts_with("@/") || imp.uri.starts_with("~/") {
                    imp.uri[2..].to_string()
                } else {
                    let base = Path::new(rel).parent().unwrap_or(Path::new(""));
                    normalize_path(&base.join(&imp.uri).to_string_lossy())
                };

                let candidates: Vec<String> = {
                    let mut c = vec![resolved_uri.clone()];
                    for ext in ["dart","py","js","jsx","ts","tsx","rb","go","rs","php","cs","swift","java","kt","mjs","cjs"] {
                        c.push(format!("{}.{}", resolved_uri, ext));
                    }
                    for ext in ["ts","tsx","js","jsx"] {
                        c.push(format!("{}/index.{}", resolved_uri, ext));
                    }
                    c
                };

                if let Some(target) = candidates.into_iter().find(|candidate| paths.contains(candidate)) {
                    import_edges.push([rel.clone(), target]);
                }
            }
        }
    }

    // ── Class → file index ──────────────────────────────────────────────────
    let mut class_file: HashMap<String, String> = HashMap::new();
    for (rel, sf) in &files {
        for cls in &sf.classes { class_file.insert(cls.name.clone(), rel.clone()); }
    }

    // ── Inheritance & reference edges ────────────────────────────────────────
    let mut inheritance_edges: Vec<[String; 2]> = Vec::new();
    let mut reference_edges: Vec<[String; 2]> = Vec::new();
    for sf in files.values() {
        for cls in &sf.classes {
            if let Some(sup) = &cls.superclass { inheritance_edges.push([cls.name.clone(), sup.clone()]); }
            for r in &cls.references {
                if class_file.contains_key(r) { reference_edges.push([cls.name.clone(), r.clone()]); }
            }
        }
    }

    // ── Route edges ──────────────────────────────────────────────────────────
    let mut route_edges: Vec<RouteEdge> = Vec::new();
    for (rel, sf) in &files {
        for route in &sf.routes {
            let methods_prefix = if route.methods.len() == 1 {
                route.methods[0].clone()
            } else {
                route.methods.join("|")
            };
            route_edges.push(RouteEdge {
                route_id: format!("{} {}", methods_prefix, route.pattern),
                framework: route.framework.clone(),
                handler: route.handler.clone(),
                file: rel.clone(),
                line: route.line,
            });
        }
    }

    // ── Symbol index ─────────────────────────────────────────────────────────
    let mut symbol_index: IndexMap<String, SymbolEntry> = IndexMap::new();
    for (rel, sf) in &files {
        for cls in &sf.classes {
            symbol_index.insert(cls.name.clone(), SymbolEntry { kind: format!("{:?}", cls.kind), file: rel.clone(), line: cls.start_line, parent: None });
            for m in &cls.methods {
                symbol_index.insert(format!("{}::{}", cls.name, m.name), SymbolEntry { kind: "method".into(), file: rel.clone(), line: m.start_line, parent: Some(cls.name.clone()) });
            }
        }
        for f in &sf.functions {
            symbol_index.insert(f.name.clone(), SymbolEntry { kind: "function".into(), file: rel.clone(), line: f.start_line, parent: None });
        }
    }

    // ── Call edges (symbol → symbol usage) ───────────────────────────────────
    let mut short_to_full: HashMap<&str, Vec<&str>> = HashMap::new();
    for key in symbol_index.keys() {
        if let Some(short) = key.split("::").last() {
            short_to_full.entry(short).or_default().push(key.as_str());
        } else {
            short_to_full.entry(key.as_str()).or_default().push(key.as_str());
        }
    }
    let noise_words: HashSet<&str> = [
        "new", "this", "self", "super", "return", "if", "else", "for", "while",
        "switch", "case", "break", "continue", "try", "catch", "throw", "async",
        "await", "import", "export", "from", "const", "let", "var", "fn", "pub",
        "mut", "use", "mod", "struct", "enum", "impl", "trait", "type", "interface",
        "class", "extends", "implements", "override", "static", "final", "void",
        "null", "true", "false", "undefined", "None", "True", "False", "print",
        "println", "console", "log", "String", "int", "bool", "double", "dynamic",
        "Object", "List", "Map", "Set", "Future", "Stream", "void", "main",
    ].iter().copied().collect();

    let mut call_edges: Vec<[String; 2]> = Vec::new();
    let mut call_edge_set: HashSet<(String, String)> = HashSet::new();

    let word_re = Regex::new(r"\b([A-Za-z_]\w*)\b").unwrap();

    for (_rel, sf) in &files {
        let full_path = root.join(&sf.rel_path);
        let src = fs::read_to_string(&full_path).unwrap_or_default();
        let lines: Vec<&str> = src.lines().collect();

        let mut boundaries: Vec<usize> = Vec::new();
        for func in &sf.functions { boundaries.push(func.start_line); }
        for cls in &sf.classes {
            boundaries.push(cls.start_line);
            for m in &cls.methods { boundaries.push(m.start_line); }
        }
        boundaries.sort();
        boundaries.dedup();

        // Process each top-level function
        for func in &sf.functions {
            let caller = func.name.clone();
            let start = func.start_line.saturating_sub(1);
            let next_boundary = boundaries.iter()
                .find(|&&b| b > func.start_line)
                .map(|&b| b.saturating_sub(1))
                .unwrap_or(lines.len());
            let end = next_boundary.min(start + 100).min(lines.len());
            let body = &lines[start..end];

            for line in body {
                for cap in word_re.captures_iter(line) {
                    let word = cap.get(1).unwrap().as_str();
                    if noise_words.contains(word) { continue; }
                    if word == caller { continue; }
                    if let Some(targets) = short_to_full.get(word) {
                        for &target in targets {
                            if target == caller { continue; }
                            let pair = (caller.clone(), target.to_string());
                            if !call_edge_set.contains(&pair) {
                                call_edge_set.insert(pair);
                                call_edges.push([caller.clone(), target.to_string()]);
                            }
                        }
                    }
                }
            }
        }

        // Process methods within classes
        for cls in &sf.classes {
            for method in &cls.methods {
                let caller = format!("{}::{}", cls.name, method.name);
                let start = method.start_line.saturating_sub(1);
                let next_boundary = boundaries.iter()
                    .find(|&&b| b > method.start_line)
                    .map(|&b| b.saturating_sub(1))
                    .unwrap_or(lines.len());
                let end = next_boundary.min(start + 100).min(lines.len());
                let body = &lines[start..end];

                for line in body {
                    for cap in word_re.captures_iter(line) {
                        let word = cap.get(1).unwrap().as_str();
                        if noise_words.contains(word) { continue; }
                        if word == method.name { continue; }
                        if let Some(targets) = short_to_full.get(word) {
                            for &target in targets {
                                if target == caller { continue; }
                                let pair = (caller.clone(), target.to_string());
                                if !call_edge_set.contains(&pair) {
                                    call_edge_set.insert(pair);
                                    call_edges.push([caller.clone(), target.to_string()]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // ── Meta ─────────────────────────────────────────────────────────────────
    let total_lines: usize    = files.values().map(|f| f.lines).sum();
    let total_classes: usize  = files.values().map(|f| f.classes.len()).sum();
    let total_functions: usize = files.values().map(|f| f.functions.len() + f.classes.iter().map(|c| c.methods.len()).sum::<usize>()).sum();
    let total_routes: usize   = files.values().map(|f| f.routes.len()).sum();

    let mut lang_counts: IndexMap<String, usize> = IndexMap::new();
    for sf in files.values() {
        *lang_counts.entry(sf.lang.clone()).or_default() += 1;
    }

    use std::time::{SystemTime, UNIX_EPOCH};
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();

    CodeGraph {
        meta: Meta {
            root: root.to_string_lossy().into(),
            total_files: files.len(),
            total_lines, total_classes, total_functions, total_routes,
            languages: lang_counts,
            generated_at: format!("unix:{}", unix),
        },
        files, import_edges, reference_edges, inheritance_edges, call_edges, route_edges, symbol_index,
    }
}
