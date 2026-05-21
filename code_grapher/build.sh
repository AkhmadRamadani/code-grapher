#!/bin/bash
set -e

# Check prerequisites
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust toolchain not found."
    echo "   Install it with: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

echo "🦀 Building code-grapher..."
cargo build --release

BIN="target/release/code-grapher"
INSTALL_DIR="/usr/local/bin"

if [ -f "$BIN" ]; then
    echo "✅ Built: $BIN"
    echo "   Size: $(du -h "$BIN" | cut -f1)"
    echo ""

    # Install globally
    echo "📦 Installing to $INSTALL_DIR/code-grapher..."
    if [ -w "$INSTALL_DIR" ]; then
        cp "$BIN" "$INSTALL_DIR/code-grapher"
    else
        sudo cp "$BIN" "$INSTALL_DIR/code-grapher"
    fi
    echo "✅ Installed globally. You can now run 'code-grapher' from anywhere."
    echo ""
    echo "Usage:"
    echo "  code-grapher /path/to/project --pretty"
    echo "  code-grapher /path/to/project -l dart,typescript --pretty"
    echo "  code-grapher . -o output.json --pretty"
else
    echo "❌ Build failed"
    exit 1
fi
