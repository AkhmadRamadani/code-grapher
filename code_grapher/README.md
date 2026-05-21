# code-grapher

A fast, language-agnostic code graph builder that statically analyzes your codebase and produces a structured JSON graph of files, classes, functions, imports, inheritance, call relationships, and routes.

Built in Rust for speed — scans 400+ files in under a second.

## Features

- **12 languages supported**: Dart, Python, JavaScript/TypeScript, Rust, Java, Kotlin, Ruby, PHP, Go, C#, Swift
- **Import resolution**: Resolves relative imports, path aliases (`@/`, `~/`), package URIs, PSR-4
- **Class detection**: Inheritance, mixins, interfaces, fields, methods, abstract classes
- **Call graph**: Function-to-function and method-to-method call edges via symbol reference analysis
- **Route detection**: Framework-aware extraction for 16+ frameworks
- **Symbol index**: Flat lookup table of all classes, functions, and methods with file/line info
- **Parallel scanning**: Uses Rayon for multi-threaded file parsing
- **Zero config**: Just point it at a directory

## Supported Frameworks (Route Detection)

| Language | Frameworks |
|----------|-----------|
| Python | Django, Flask, FastAPI |
| JS/TS | Express, NestJS, React Router, SvelteKit |
| PHP | Laravel |
| Ruby | Rails |
| Java/Kotlin | Spring |
| Go | Gin, chi, gorilla/mux |
| Rust | Axum, Actix, Rocket |
| C# | ASP.NET |
| Swift | Vapor |

## Installation

### Prerequisites

- **Rust toolchain** (cargo + rustc). Install via [rustup](https://rustup.rs):
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

### From source

```bash
git clone https://github.com/youruser/code-grapher.git
cd code-grapher
./build.sh
```

This builds a release binary and installs it to `/usr/local/bin/code-grapher`.

### Manual

```bash
cargo install --path .
```

## Usage

```bash
# Scan current directory
code-grapher .

# Scan a project with pretty-printed output
code-grapher /path/to/project --pretty

# Filter by language
code-grapher . -l dart --pretty
code-grapher . -l typescript,python --pretty

# Custom output path
code-grapher . -o my_graph.json --pretty

# Custom exclusions
code-grapher . -e "node_modules,.git,build,test"
```

## Output

By default, outputs to `.code-grapher/code_graph.json` inside the scanned directory, plus a `.code-grapher/code_graph.md` summary.

### JSON Structure

```json
{
  "meta": {
    "root": "/path/to/project",
    "total_files": 439,
    "total_lines": 86323,
    "total_classes": 856,
    "total_functions": 1939,
    "total_routes": 0,
    "languages": { "dart": 439 },
    "generated_at": "unix:1779365958"
  },
  "files": {
    "lib/main.dart": {
      "rel_path": "lib/main.dart",
      "lang": "dart",
      "lines": 42,
      "imports": [...],
      "classes": [...],
      "functions": [...],
      "routes": [],
      "is_entry_point": true
    }
  },
  "import_edges": [["lib/main.dart", "lib/app.dart"]],
  "inheritance_edges": [["HomePage", "StatelessWidget"]],
  "call_edges": [["buildApp", "createRouter"]],
  "reference_edges": [["HomePage", "AppBar"]],
  "route_edges": [...],
  "symbol_index": {
    "HomePage": { "kind": "StatelessWidget", "file": "lib/main.dart", "line": 10, "parent": null },
    "HomePage::build": { "kind": "method", "file": "lib/main.dart", "line": 12, "parent": "HomePage" }
  }
}
```

### Edge Types

| Edge | Meaning |
|------|---------|
| `import_edges` | File A imports File B |
| `inheritance_edges` | Class A extends/implements Class B |
| `call_edges` | Function/method A references Function/method B |
| `reference_edges` | Class A uses/instantiates Class B (Dart widgets) |
| `route_edges` | Route pattern maps to handler symbol |

## CLI Options

```
Usage: code-grapher [OPTIONS] [ROOT]

Arguments:
  [ROOT]  Root directory to scan [default: .]

Options:
  -o, --output <OUTPUT>    Output JSON file path
  -s, --summary            Write Markdown summary [default: true]
  -e, --exclude <EXCLUDE>  Comma-separated dirs to exclude
  -p, --pretty             Pretty-print JSON output
  -l, --lang <LANG>        Filter languages (e.g. "dart,python")
  -h, --help               Print help
  -V, --version            Print version
```

## Project Structure

```
src/
├── main.rs              # CLI + entry point
├── models.rs            # Data model structs
├── lang.rs              # Language detection
├── routes.rs            # Route pattern detection (16+ frameworks)
├── graph.rs             # Graph builder + call edge analysis
├── summary.rs           # Markdown summary writer
└── parsers/
    ├── mod.rs           # Parser dispatcher
    ├── dart.rs          # Dart/Flutter parser
    ├── python.rs        # Python parser
    ├── js_ts.rs         # JavaScript/TypeScript parser
    ├── rust_lang.rs     # Rust parser
    ├── go.rs            # Go parser
    ├── java_kotlin.rs   # Java/Kotlin parser
    ├── ruby.rs          # Ruby parser
    ├── php.rs           # PHP parser
    ├── csharp.rs        # C# parser
    └── swift.rs         # Swift parser
```

## Companion Viewer

The output JSON is designed to be visualized with the companion **Graph Viewer** web app (Next.js + D3.js force graph). Drop the `code_graph.json` into the viewer to explore:

- **Files view** — import dependency graph
- **Classes view** — inheritance hierarchy
- **Calls view** — function/method call graph
- **Routes view** — API route → handler mapping

## Use Cases

- **Codebase exploration** — Understand unfamiliar projects at a glance
- **Architecture review** — Spot circular dependencies, god classes, orphan files
- **AI agent context** — Feed the graph to LLMs for code-aware assistance
- **Documentation** — Auto-generate dependency diagrams
- **Refactoring** — Identify tightly coupled modules before splitting

## Performance

| Project | Files | Lines | Time |
|---------|-------|-------|------|
| Flutter app (439 files) | 439 | 86K | 0.5s |
| Next.js app (12 files) | 12 | 1.2K | 0.1s |
| Rust CLI (17 files) | 17 | 2K | 0.1s |

## License

MIT
