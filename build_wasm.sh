#!/bin/bash
# Build script for Ilumina PWA
# Compiles Rust to WebAssembly and generates web assets

set -e

echo "🎨 Building Ilumina PWA..."

# Check if wasm-bindgen is installed
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Installing wasm-bindgen-cli..."
    cargo install wasm-bindgen-cli --locked
fi

# Add wasm target if not present
echo "Ensuring wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

# Clean previous build
echo "Cleaning previous builds..."
rm -rf target/wasm32-unknown-unknown/release/*.wasm web/ilumina.js web/ilumina_bg.wasm

# Build WASM in release mode
echo "Building WASM binary (release mode)..."
cargo build --lib --target wasm32-unknown-unknown --release

# Generate JS bindings
echo "Generating JavaScript bindings..."
wasm-bindgen \
  target/wasm32-unknown-unknown/release/ilumina.wasm \
  --out-dir web \
  --target web \
  --no-typescript

# Copy the bundled gallery for local PWA testing and deployment.
rm -rf web/imgs
cp -R imgs web/

# Optimize WASM if wasm-opt is available
if command -v wasm-opt &> /dev/null; then
    echo "Optimizing WASM binary..."
    wasm-opt -Oz web/ilumina_bg.wasm -o web/ilumina_bg.wasm
else
    echo "⚠️  wasm-opt not found. Install with: npm install -g wasm-opt"
fi

# Show file sizes
echo ""
echo "📦 Build artifacts:"
ls -lh web/ilumina.js web/ilumina_bg.wasm 2>/dev/null || echo "Files not found"
wc -c web/ilumina_bg.wasm 2>/dev/null | awk '{print "  WASM size: " $1 " bytes"}'

echo ""
echo "✅ Build complete!"
echo ""
echo "To test locally:"
echo "  cd web"
echo "  python3 -m http.server 8000"
echo "  # Open http://localhost:8000"
echo ""
echo "To deploy:"
echo "  git add web/ilumina.js web/ilumina_bg.wasm"
echo "  git commit -m 'Build: Update PWA assets'"
echo "  git push origin main"
