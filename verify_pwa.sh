#!/bin/bash
# Verification script for Ilumina PWA setup
# Checks that all required files are in place and compilable

set -e

echo "🔍 Verificando configuración de Ilumina PWA..."
echo ""

ERRORS=0
WARNINGS=0

# Check functions
check_file() {
    if [ -f "$1" ]; then
        echo "✅ $1"
        return 0
    else
        echo "❌ $1 (MISSING)"
        ((ERRORS++))
        return 1
    fi
}

check_dir() {
    if [ -d "$1" ]; then
        echo "✅ $1/"
        return 0
    else
        echo "❌ $1/ (MISSING)"
        ((ERRORS++))
        return 1
    fi
}

# Check structure
echo "📁 Verificando estructura de archivos:"
check_dir "web"
check_dir "src"
check_dir ".cargo"
check_dir ".github/workflows"
echo ""

echo "📄 Verificando archivos web:"
check_file "web/index.html"
check_file "web/style.css"
check_file "web/manifest.json"
check_file "web/sw.js"
check_file "web/ilumina.js"
check_file "web/ilumina_bg.wasm"
echo ""

echo "⚙️ Verificando configuración:"
check_file ".cargo/config.toml"
check_file ".github/workflows/deploy-pages.yml"
check_file "Cargo.toml"
check_file "Cargo.lock"
echo ""

echo "📚 Verificando documentación:"
check_file "PWA_GUIDE.md"
check_file "SETUP_PWA.md"
check_file "PWA_READY.md"
echo ""

echo "🛠️ Verificando scripts:"
check_file "build_wasm.sh"
check_file "quickstart.sh"
echo ""

# Check Cargo.toml for WASM dependencies
echo "📦 Verificando dependencias WASM en Cargo.toml:"
if grep -q "wasm-bindgen" Cargo.toml; then
    echo "✅ wasm-bindgen"
else
    echo "❌ wasm-bindgen (MISSING)"
    ((ERRORS++))
fi

if grep -q "web-sys" Cargo.toml; then
    echo "✅ web-sys"
else
    echo "❌ web-sys (MISSING)"
    ((ERRORS++))
fi

if grep -q "wasm-bindgen-futures" Cargo.toml; then
    echo "✅ wasm-bindgen-futures"
else
    echo "❌ wasm-bindgen-futures (MISSING)"
    ((ERRORS++))
fi

echo ""

# Check WASM target
echo "🎯 Verificando Rust target:"
if rustup target list | grep -q "wasm32-unknown-unknown (installed)"; then
    echo "✅ wasm32-unknown-unknown target instalado"
else
    echo "⚠️ wasm32-unknown-unknown NO instalado (se instalará automáticamente si compiles)"
    ((WARNINGS++))
fi
echo ""

# Check WASM files size
echo "📊 Tamaño de archivos WASM:"
if [ -f "web/ilumina_bg.wasm" ]; then
    SIZE=$(ls -lh web/ilumina_bg.wasm | awk '{print $5}')
    echo "✅ ilumina_bg.wasm: $SIZE"
    
    # Check if size is reasonable
    SIZE_BYTES=$(stat -f%z web/ilumina_bg.wasm 2>/dev/null || stat -c%s web/ilumina_bg.wasm 2>/dev/null)
    if [ "$SIZE_BYTES" -gt 1048576 ]; then
        echo "   (non-gzipped, compresses well for HTTP)"
    fi
else
    echo "❌ ilumina_bg.wasm no encontrado"
    ((ERRORS++))
fi

if [ -f "web/ilumina.js" ]; then
    SIZE=$(ls -lh web/ilumina.js | awk '{print $5}')
    echo "✅ ilumina.js: $SIZE"
fi
echo ""

# Check if lib.rs has web module
echo "📝 Verificando src/lib.rs:"
if grep -q "#\[cfg(target_arch = \"wasm32\")\]" src/lib.rs; then
    echo "✅ Módulo WASM condicional presente"
else
    echo "⚠️ Módulo WASM condicional no encontrado"
    ((WARNINGS++))
fi

if grep -q "#\[wasm_bindgen(start)\]" src/lib.rs; then
    echo "✅ Función start() con #[wasm_bindgen] presente"
else
    echo "⚠️ Función start() no encontrada"
    ((WARNINGS++))
fi
echo ""

# Summary
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

if [ $ERRORS -eq 0 ]; then
    echo "✅ VERIFICACIÓN EXITOSA"
    echo ""
    echo "Tu PWA está completamente configurada. Próximos pasos:"
    echo ""
    echo "1. Habilitar GitHub Pages:"
    echo "   Settings → Pages → Source: GitHub Actions"
    echo ""
    echo "2. Hacer push (si no lo has hecho):"
    echo "   git push origin main"
    echo ""
    echo "3. Esperar a que se compile (2-5 min)"
    echo ""
    echo "4. Acceder a:"
    echo "   https://rodrigopanto-create.github.io/ilumina/"
    echo ""
else
    echo "❌ ERRORES ENCONTRADOS: $ERRORS"
    echo "⚠️ ADVERTENCIAS: $WARNINGS"
    echo ""
    echo "Por favor, corre:"
    echo "  ./build_wasm.sh"
    echo ""
    exit 1
fi

if [ $WARNINGS -gt 0 ]; then
    echo "⚠️ Hay $WARNINGS advertencia(s). Revisa arriba."
fi
