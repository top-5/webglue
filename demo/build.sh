#!/usr/bin/env bash
# Build script for WASM target

set -e

echo "🦀 Building Rust WebGL renderer for WASM..."

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "❌ wasm-pack not found. Installing..."
    cargo install wasm-pack
fi

# Build for web target
echo "📦 Running wasm-pack build..."
wasm-pack build \
    --target web \
    --out-dir pkg \
    --out-name webgl_renderer \
    --release

echo "✅ Build complete!"
echo ""
echo "📂 Output directory: pkg/"
echo "🌐 Test page: www/index.html"
echo ""
echo "To test locally:"
echo "  1. Start a local server: python3 -m http.server 8000"
echo "  2. Open: http://localhost:8000/www/"
