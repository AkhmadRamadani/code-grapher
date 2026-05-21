pub mod dart;
pub mod python;
pub mod js_ts;
pub mod rust_lang;
pub mod go;
pub mod java_kotlin;
pub mod ruby;
pub mod php;
pub mod csharp;
pub mod swift;

use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::lang::Lang;
use crate::models::SourceFile;
use crate::routes::{extract_routes, RoutePatterns};

/// Thin wrapper; each language dispatches to its own parse routine.
pub fn parse_source_file(
    path: &Path,
    root: &Path,
    lang: Lang,
    rp: Arc<RoutePatterns>,
) -> Option<SourceFile> {
    let src = fs::read_to_string(path).ok()?;
    let rel_path = path.strip_prefix(root).unwrap_or(path).to_string_lossy().to_string();
    let filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let total_lines = src.lines().count();
    let routes = extract_routes(&src, lang, &filename, &rp);

    match lang {
        Lang::Dart => dart::parse_dart(&src, path, root, &rel_path, total_lines, routes),
        Lang::Python => python::parse_python(&src, &rel_path, total_lines, routes),
        Lang::JavaScript | Lang::TypeScript => js_ts::parse_js_ts(&src, &rel_path, total_lines, routes, lang),
        Lang::Rust => rust_lang::parse_rust(&src, &rel_path, total_lines, routes),
        Lang::Go => go::parse_go(&src, &rel_path, total_lines, routes),
        Lang::Java | Lang::Kotlin => java_kotlin::parse_java_kotlin(&src, &rel_path, total_lines, routes, lang),
        Lang::Ruby => ruby::parse_ruby(&src, &rel_path, total_lines, routes),
        Lang::Php => php::parse_php(&src, &rel_path, total_lines, routes),
        Lang::CSharp => csharp::parse_csharp(&src, &rel_path, total_lines, routes),
        Lang::Swift => swift::parse_swift(&src, &rel_path, total_lines, routes),
    }
}
