# Code Grapher

A toolkit for statically analyzing codebases and visualizing their architecture as interactive graphs.

Scan any project → get a structured JSON graph → explore it visually.

```
┌─────────────────┐         ┌──────────────┐         ┌─────────────────┐
│  Your Codebase  │──scan──▶│  code_graph   │──load──▶│  Graph Viewer   │
│  (any language) │         │    .json      │         │  (interactive)  │
└─────────────────┘         └──────────────┘         └─────────────────┘
```

## Screenshots

### CLI Output

<img src="./images/ss-result.png" width="600" alt="code-grapher CLI result" />

### Graph Viewer

<img src="./images/ss-ui-1.png" width="700" alt="Graph Viewer - Files view" />

<img src="./images/ss-ui-2.png" width="700" alt="Graph Viewer - Classes view" />

<img src="./images/ss-ui-3.png" width="700" alt="Graph Viewer - Calls view" />

## Packages

| Package | Path | Description |
|---------|------|-------------|
| **[code-grapher](./code_grapher)** | `code_grapher/` | Rust CLI that scans source code and outputs a structured graph JSON |
| **[graph-viewer](./ui)** | `ui/` | Next.js web app that visualizes the graph with D3.js force layout |

## Quick Start

### 1. Build the CLI

```bash
cd code_grapher
./build.sh
```

> Requires [Rust](https://rustup.rs). The script builds and installs `code-grapher` globally.

### 2. Scan a project

```bash
code-grapher /path/to/your/project --pretty
```

This creates `.code-grapher/code_graph.json` inside the target directory.

### 3. Visualize

```bash
cd ui
npm install
npm run dev
```

Open [http://localhost:3000](http://localhost:3000) and drop the `code_graph.json` file.

## What It Detects

| Feature | Details |
|---------|---------|
| **Languages** | Dart, Python, JS/TS, Rust, Java, Kotlin, Ruby, PHP, Go, C#, Swift |
| **Imports** | Relative, aliased (`@/`, `~/`), package URIs, PSR-4 |
| **Classes** | Inheritance, mixins, interfaces, fields, methods |
| **Functions** | Top-level and class methods with params/return types |
| **Call graph** | Which functions/methods reference which other symbols |
| **Routes** | Django, Flask, FastAPI, Express, NestJS, Laravel, Rails, Spring, Gin, Axum, Actix, ASP.NET, Vapor, React Router, SvelteKit |

## View Modes

The viewer auto-detects available modes from the data:

- **Files** — Import dependency graph between source files
- **Classes** — Inheritance and composition hierarchy
- **Calls** — Function/method call relationships
- **Routes** — API endpoints mapped to handler functions

All modes support folder filtering to zoom into specific parts of the codebase.

## Repository Structure

```
grapher/
├── code_grapher/          # Rust CLI tool
│   ├── src/
│   │   ├── main.rs        # CLI entry point
│   │   ├── models.rs      # Data model
│   │   ├── lang.rs        # Language detection
│   │   ├── routes.rs      # Route pattern detection
│   │   ├── graph.rs       # Graph builder + call edges
│   │   ├── summary.rs     # Markdown summary writer
│   │   └── parsers/       # Per-language parsers (10 languages)
│   ├── build.sh           # Build + install script
│   ├── Cargo.toml
│   └── README.md
├── ui/                    # Next.js graph viewer
│   ├── app/               # Pages + layout
│   ├── components/        # DropZone, GraphCanvas, Sidebar, Tooltip
│   ├── lib/               # Types + graph processing logic
│   ├── package.json
│   └── README.md
└── README.md              # ← You are here
```

## Prerequisites

| Tool | Required for | Install |
|------|-------------|---------|
| Rust | `code_grapher` | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| Node.js 18+ | `ui` | [nodejs.org](https://nodejs.org) |

## License

MIT
