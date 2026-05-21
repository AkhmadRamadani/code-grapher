use serde::{Deserialize, Serialize};
use std::collections::HashSet;

// ─── LANGUAGE DETECTION ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    Dart,
    Python,
    JavaScript,
    TypeScript,
    Rust,
    Java,
    Kotlin,
    Ruby,
    Php,
    Go,
    CSharp,
    Swift,
}

impl Lang {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext {
            "dart" => Some(Lang::Dart),
            "py" => Some(Lang::Python),
            "js" | "mjs" | "cjs" => Some(Lang::JavaScript),
            "ts" | "tsx" => Some(Lang::TypeScript),
            "rs" => Some(Lang::Rust),
            "java" => Some(Lang::Java),
            "kt" | "kts" => Some(Lang::Kotlin),
            "rb" => Some(Lang::Ruby),
            "php" => Some(Lang::Php),
            "go" => Some(Lang::Go),
            "cs" => Some(Lang::CSharp),
            "swift" => Some(Lang::Swift),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Lang::Dart => "dart",
            Lang::Python => "python",
            Lang::JavaScript => "javascript",
            Lang::TypeScript => "typescript",
            Lang::Rust => "rust",
            Lang::Java => "java",
            Lang::Kotlin => "kotlin",
            Lang::Ruby => "ruby",
            Lang::Php => "php",
            Lang::Go => "go",
            Lang::CSharp => "csharp",
            Lang::Swift => "swift",
        }
    }
}

pub fn parse_lang_filter(raw: &str) -> HashSet<Lang> {
    raw.split(',')
        .map(|s| s.trim().to_lowercase())
        .filter_map(|s| match s.as_str() {
            "dart" => Some(Lang::Dart),
            "python" | "py" => Some(Lang::Python),
            "javascript" | "js" => Some(Lang::JavaScript),
            "typescript" | "ts" => Some(Lang::TypeScript),
            "rust" | "rs" => Some(Lang::Rust),
            "java" => Some(Lang::Java),
            "kotlin" | "kt" => Some(Lang::Kotlin),
            "ruby" | "rb" => Some(Lang::Ruby),
            "php" => Some(Lang::Php),
            "go" => Some(Lang::Go),
            "csharp" | "cs" | "c#" => Some(Lang::CSharp),
            "swift" => Some(Lang::Swift),
            _ => None,
        })
        .collect()
}
