/// code_graph — language-agnostic code graph builder with framework-aware route detection.
///
/// Supported languages  : Dart, Python, JavaScript/TypeScript, Rust, Java/Kotlin, Ruby, PHP, Go, C#, Swift
/// Framework routing    : Django, Flask, FastAPI, Express, NestJS, Laravel, Rails,
///                        Spring, Gin/chi/gorilla/mux, Axum/actix/Rocket, ASP.NET, Vapor,
///                        React Router, SvelteKit

mod lang;
mod models;
mod routes;
mod parsers;
mod graph;
mod summary;
mod split;

use clap::Parser;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

use crate::lang::parse_lang_filter;
use crate::graph::build_graph;
use crate::summary::write_summary;
use crate::split::write_split_output;

// ─── CLI ─────────────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(
    name = "code-grapher",
    about = "Language-agnostic code graph builder with framework-aware route detection",
    version = "1.0.0"
)]
struct Cli {
    /// Root directory to scan (default: current directory)
    #[arg(default_value = ".")]
    root: PathBuf,

    /// Output JSON file (default: .code-grapher/code_graph.json inside root)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Also write a Markdown summary alongside the JSON (enabled by default)
    #[arg(short, long, default_value_t = true)]
    summary: bool,

    /// Comma-separated directory/component names to exclude
    #[arg(
        short,
        long,
        default_value = "node_modules,.git,target,build,dist,.dart_tool,.pub-cache,\
                         __pycache__,.venv,venv,vendor,ios,android,macos,windows,linux,web,.code-grapher"
    )]
    exclude: String,

    /// Pretty-print the JSON output
    #[arg(short, long)]
    pretty: bool,

    /// Restrict to specific language(s); comma-separated (e.g. "python,rust")
    /// Leave empty to auto-detect all supported languages.
    #[arg(short, long, default_value = "")]
    lang: String,

    /// Generate AI-friendly split output (lite JSON + per-folder chunks)
    #[arg(long, default_value_t = false)]
    split: bool,
}

// ─── MAIN ─────────────────────────────────────────────────────────────────────

fn main() {
    let cli = Cli::parse();
    let root = cli.root.canonicalize().unwrap_or_else(|_| cli.root.clone());
    let excludes: HashSet<String> = cli.exclude.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let lang_filter = parse_lang_filter(&cli.lang);

    // Determine output path: default to .code-grapher/code_graph.json inside root
    let output_path = cli.output.unwrap_or_else(|| root.join(".code-grapher").join("code_graph.json"));

    // Ensure output directory exists
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).expect("Failed to create output directory");
    }

    let lang_desc = if lang_filter.is_empty() {
        "all languages".to_string()
    } else {
        lang_filter.iter().map(|l| l.as_str()).collect::<Vec<_>>().join(", ")
    };

    eprintln!("🦀 code-grapher v1.0.0");
    eprintln!("📁 Scanning: {} ({})", root.display(), lang_desc);

    let t0 = std::time::Instant::now();
    let graph = build_graph(&root, &excludes, &lang_filter);

    eprintln!("✅ Scanned {} files ({} lines) in {:.2}s",
        graph.meta.total_files, graph.meta.total_lines, t0.elapsed().as_secs_f64());
    eprintln!("   Languages: {:?}", graph.meta.languages);
    eprintln!("   Classes:{} Functions:{} Routes:{} ImportEdges:{} CallEdges:{} RouteEdges:{}",
        graph.meta.total_classes, graph.meta.total_functions, graph.meta.total_routes,
        graph.import_edges.len(), graph.call_edges.len(), graph.route_edges.len());

    let json_str = if cli.pretty {
        serde_json::to_string_pretty(&graph)
    } else {
        serde_json::to_string(&graph)
    }.expect("JSON serialisation failed");

    fs::write(&output_path, &json_str).expect("Write failed");
    eprintln!("💾 Graph → {}", output_path.display());

    if cli.summary {
        let summary_path = output_path.with_extension("md");
        write_summary(&graph, &summary_path);
        eprintln!("📄 Summary → {}", summary_path.display());
    }

    if cli.split {
        let output_dir = output_path.parent().unwrap_or(std::path::Path::new("."));
        write_split_output(&graph, output_dir);
    }

    println!("{}", serde_json::to_string_pretty(&graph.meta).unwrap());
}
