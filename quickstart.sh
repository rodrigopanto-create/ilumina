#!/bin/bash
# Quick start script for Ilumina PWA development

echo "🎨 Ilumina PWA - Quick Start"
echo ""

# Check Rust
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust no está instalado"
    echo "Instálalo desde https://rustup.rs/"
    exit 1
fi

echo "✅ Rust found: $(rustc --version)"
echo ""

# Check target
if ! rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo "Installing wasm32-unknown-unknown target..."
    rustup target add wasm32-unknown-unknown
fi

echo "✅ WASM target ready"
echo ""

# Offer options
echo "¿Qué quieres hacer?"
echo ""
echo "1) Compilar WASM para web"
echo "2) Iniciar servidor local para testing"
echo "3) Compilar app de escritorio"
echo "4) Ver documentación PWA"
echo ""
read -p "Selecciona (1-4): " choice

case $choice in
    1)
        echo "🏗️ Compilando WASM..."
        ./build_wasm.sh
        ;;
    2)
        if [ ! -f "web/index.html" ]; then
            echo "❌ Primero debes compilar el WASM (opción 1)"
            exit 1
        fi
        echo "🚀 Iniciando servidor en http://localhost:8000"
        cd web
        python3 -m http.server 8000
        ;;
    3)
        echo "🖥️ Compilando app de escritorio..."
        cargo run --release
        ;;
    4)
        if command -v less &> /dev/null; then
            less PWA_GUIDE.md
        else
            cat PWA_GUIDE.md
        fi
        ;;
    *)
        echo "Opción inválida"
        exit 1
        ;;
esac
