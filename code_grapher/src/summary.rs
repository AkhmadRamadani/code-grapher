use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

use crate::models::CodeGraph;

// ─── SUMMARY WRITER ──────────────────────────────────────────────────────────

pub fn write_summary(graph: &CodeGraph, out: &Path) {
    let mut buf = String::new();

    writeln!(buf, "# Code Graph — Agent Summary").unwrap();
    writeln!(buf, "Generated: {} | Root: {}", graph.meta.generated_at, graph.meta.root).unwrap();
    writeln!(buf).unwrap();
    writeln!(buf, "## Stats").unwrap();
    writeln!(buf, "- Source files : {}", graph.meta.total_files).unwrap();
    writeln!(buf, "- Total lines  : {}", graph.meta.total_lines).unwrap();
    writeln!(buf, "- Classes      : {}", graph.meta.total_classes).unwrap();
    writeln!(buf, "- Functions    : {}", graph.meta.total_functions).unwrap();
    writeln!(buf, "- Routes       : {}", graph.meta.total_routes).unwrap();
    writeln!(buf).unwrap();
    writeln!(buf, "## Languages").unwrap();
    for (lang, count) in &graph.meta.languages {
        writeln!(buf, "- {}: {} files", lang, count).unwrap();
    }

    writeln!(buf).unwrap();
    writeln!(buf, "## Entry Points").unwrap();
    for sf in graph.files.values() {
        if sf.is_entry_point { writeln!(buf, "- {}", sf.rel_path).unwrap(); }
    }

    writeln!(buf).unwrap();
    writeln!(buf, "## Routes ({} total)", graph.meta.total_routes).unwrap();
    writeln!(buf, "| Framework | Method | Pattern | Handler | File | Line |").unwrap();
    writeln!(buf, "|-----------|--------|---------|---------|------|------|").unwrap();
    for (rel, sf) in &graph.files {
        for r in &sf.routes {
            writeln!(buf, "| {} | {} | `{}` | `{}` | {} | {} |",
                r.framework, r.methods.join(","), r.pattern, r.handler, rel, r.line).unwrap();
        }
    }

    writeln!(buf).unwrap();
    writeln!(buf, "## Route → Handler Edges ({} edges)", graph.route_edges.len()).unwrap();
    for e in &graph.route_edges {
        writeln!(buf, "  [{}] {} → {} @ {}:{}", e.framework, e.route_id, e.handler, e.file, e.line).unwrap();
    }

    writeln!(buf).unwrap();
    writeln!(buf, "## Import Edges ({} edges)", graph.import_edges.len()).unwrap();
    for e in &graph.import_edges { writeln!(buf, "  {} → {}", e[0], e[1]).unwrap(); }

    writeln!(buf).unwrap();
    writeln!(buf, "## Inheritance Edges ({} edges)", graph.inheritance_edges.len()).unwrap();
    for e in &graph.inheritance_edges { writeln!(buf, "  {} extends {}", e[0], e[1]).unwrap(); }

    writeln!(buf).unwrap();
    writeln!(buf, "## Call Edges ({} edges)", graph.call_edges.len()).unwrap();
    for e in &graph.call_edges { writeln!(buf, "  {} → {}", e[0], e[1]).unwrap(); }

    writeln!(buf).unwrap();
    writeln!(buf, "## Symbol Index ({} symbols)", graph.symbol_index.len()).unwrap();
    for (sym, entry) in &graph.symbol_index {
        writeln!(buf, "  {} [{}] @ {}:{}", sym, entry.kind, entry.file, entry.line).unwrap();
    }

    fs::write(out, buf).expect("Failed to write summary");
}
