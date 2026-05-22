use indexmap::IndexMap;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::models::*;

// ─── LITE GRAPH (compact, AI-friendly) ───────────────────────────────────────

#[derive(Serialize)]
struct LiteGraph {
    meta: Meta,
    /// file_path → { lang, lines, imports: [uri], exports: [name], classes: [name], functions: [name] }
    files: IndexMap<String, LiteFile>,
    import_edges: Vec<[String; 2]>,
    inheritance_edges: Vec<[String; 2]>,
    /// Only top 500 call edges (sorted by most-connected callers)
    call_edges: Vec<[String; 2]>,
    route_edges: Vec<LiteRouteEdge>,
}

#[derive(Serialize)]
struct LiteFile {
    lang: String,
    lines: usize,
    imports: Vec<String>,
    exports: Vec<String>,
    classes: Vec<LiteClass>,
    functions: Vec<String>,
    routes: Vec<String>,
}

#[derive(Serialize)]
struct LiteClass {
    name: String,
    kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    superclass: Option<String>,
    methods: Vec<String>,
}

#[derive(Serialize)]
struct LiteRouteEdge {
    route: String,
    handler: String,
    file: String,
}

// ─── FOLDER CHUNK ────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct FolderChunk {
    folder: String,
    file_count: usize,
    total_lines: usize,
    files: IndexMap<String, SourceFile>,
    import_edges: Vec<[String; 2]>,
    inheritance_edges: Vec<[String; 2]>,
    call_edges: Vec<[String; 2]>,
}

// ─── PUBLIC API ──────────────────────────────────────────────────────────────

pub fn write_split_output(graph: &CodeGraph, output_dir: &Path) {
    // 1. Write lite version
    write_lite(graph, output_dir);

    // 2. Write per-folder chunks
    write_folder_chunks(graph, output_dir);
}

fn write_lite(graph: &CodeGraph, output_dir: &Path) {
    let mut lite_files: IndexMap<String, LiteFile> = IndexMap::new();

    for (key, sf) in &graph.files {
        let imports: Vec<String> = sf.imports.iter()
            .filter(|i| i.kind == ImportKind::Relative)
            .map(|i| i.uri.clone())
            .collect();

        let classes: Vec<LiteClass> = sf.classes.iter().map(|c| LiteClass {
            name: c.name.clone(),
            kind: format!("{:?}", c.kind).to_lowercase(),
            superclass: c.superclass.clone(),
            methods: c.methods.iter().map(|m| m.name.clone()).collect(),
        }).collect();

        let functions: Vec<String> = sf.functions.iter().map(|f| f.name.clone()).collect();

        let routes: Vec<String> = sf.routes.iter()
            .map(|r| format!("{} {}", r.methods.join(","), r.pattern))
            .collect();

        lite_files.insert(key.clone(), LiteFile {
            lang: sf.lang.clone(),
            lines: sf.lines,
            imports,
            exports: sf.exports.clone(),
            classes,
            functions,
            routes,
        });
    }

    let route_edges: Vec<LiteRouteEdge> = graph.route_edges.iter().map(|e| LiteRouteEdge {
        route: e.route_id.clone(),
        handler: e.handler.clone(),
        file: e.file.clone(),
    }).collect();

    // Cap call edges at 500 for AI-friendly size
    let call_edges: Vec<[String; 2]> = graph.call_edges.iter().take(500).cloned().collect();

    let lite = LiteGraph {
        meta: graph.meta.clone(),
        files: lite_files,
        import_edges: graph.import_edges.clone(),
        inheritance_edges: graph.inheritance_edges.clone(),
        call_edges,
        route_edges,
    };

    let path = output_dir.join("code_graph_lite.json");
    let json = serde_json::to_string_pretty(&lite).expect("Failed to serialize lite graph");
    fs::write(&path, json).expect("Failed to write lite graph");
    eprintln!("📦 Lite graph → {}", path.display());
}

fn write_folder_chunks(graph: &CodeGraph, output_dir: &Path) {
    // Group files by second-level folder (e.g. lib/core, lib/features)
    // Files directly in a top-level folder go under "lib" (not "lib/filename.dart")
    let mut folder_map: HashMap<String, Vec<String>> = HashMap::new();
    for key in graph.files.keys() {
        let parts: Vec<&str> = key.split('/').collect();
        let folder = if parts.len() >= 3 {
            // e.g. lib/core/helper/file.dart → lib/core
            format!("{}/{}", parts[0], parts[1])
        } else {
            // e.g. lib/main.dart → lib
            parts[0].to_string()
        };
        folder_map.entry(folder).or_default().push(key.clone());
    }

    // Only split if there are multiple folders
    if folder_map.len() <= 1 {
        return;
    }

    let chunks_dir = output_dir.join("chunks");
    fs::create_dir_all(&chunks_dir).expect("Failed to create chunks directory");

    for (folder, file_keys) in &folder_map {
        let file_set: HashSet<&str> = file_keys.iter().map(|s| s.as_str()).collect();

        let mut files: IndexMap<String, SourceFile> = IndexMap::new();
        for key in file_keys {
            if let Some(sf) = graph.files.get(key) {
                files.insert(key.clone(), sf.clone());
            }
        }

        // Filter edges to those involving files in this folder
        let import_edges: Vec<[String; 2]> = graph.import_edges.iter()
            .filter(|e| file_set.contains(e[0].as_str()) || file_set.contains(e[1].as_str()))
            .cloned()
            .collect();

        // Filter inheritance edges to classes in this folder
        let folder_classes: HashSet<String> = files.values()
            .flat_map(|f| f.classes.iter().map(|c| c.name.clone()))
            .collect();

        let inheritance_edges: Vec<[String; 2]> = graph.inheritance_edges.iter()
            .filter(|e| folder_classes.contains(&e[0]) || folder_classes.contains(&e[1]))
            .cloned()
            .collect();

        // Filter call edges to symbols in this folder
        let folder_symbols: HashSet<String> = files.values()
            .flat_map(|f| {
                let top: Vec<String> = f.functions.iter().map(|func| func.name.clone()).collect();
                let methods: Vec<String> = f.classes.iter()
                    .flat_map(|c| c.methods.iter().map(|m| format!("{}::{}", c.name, m.name)))
                    .collect();
                top.into_iter().chain(methods)
            })
            .collect();

        let call_edges: Vec<[String; 2]> = graph.call_edges.iter()
            .filter(|e| folder_symbols.contains(&e[0]) || folder_symbols.contains(&e[1]))
            .cloned()
            .collect();

        let total_lines: usize = files.values().map(|f| f.lines).sum();

        let chunk = FolderChunk {
            folder: folder.clone(),
            file_count: files.len(),
            total_lines,
            files,
            import_edges,
            inheritance_edges,
            call_edges,
        };

        let safe_name = folder.replace('/', "_").replace('\\', "_");
        let chunk_path = chunks_dir.join(format!("{}.json", safe_name));
        let json = serde_json::to_string_pretty(&chunk).expect("Failed to serialize chunk");
        fs::write(&chunk_path, json).expect("Failed to write chunk");
    }

    eprintln!("📂 Folder chunks ({}) → {}", folder_map.len(), chunks_dir.display());
}
