# 🚀 Guía Rápida: PWA en GitHub Pages

## Pasos para habilitar GitHub Pages con PWA

### 1️⃣ Configurar repositorio (una sola vez)

```bash
# Asegúrate de estar en la rama main
git checkout main

# Si necesitas cambiar la rama por defecto:
# Ve a Settings → Branches → Default branch → selecciona "main"
```

### 2️⃣ Compilar WASM

```bash
# En la raíz del proyecto
./build_wasm.sh

# O manualmente:
cargo build --lib --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/ilumina.wasm \
  --out-dir web --target web --no-typescript
```

### 3️⃣ Commitear cambios

```bash
git add .
git commit -m "Setup: Configure PWA for GitHub Pages

- Add web/ directory with HTML, CSS, manifest
- Configure Service Worker for offline support
- Add GitHub Actions workflow for auto-deployment
- Include build script for WASM compilation

Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>"
git push origin main
```

### 4️⃣ Habilitar GitHub Pages

**En GitHub:**

1. Ve a tu repositorio **Settings**
2. Scroll a **Pages** (en la izquierda)
3. Source → selecciona **GitHub Actions**
4. Espera a que se complete el deployment (ves el checkmark verde)

### 5️⃣ Accede a tu app

Tu app estará en:
```
https://[tu-usuario].github.io/ilumina/
```

---

## 🔄 Flujo de desarrollo

### Cambios en el código Rust

```bash
# 1. Modifica src/app.rs u otro archivo
# 2. Compila WASM
./build_wasm.sh

# 3. Prueba localmente
cd web
python3 -m http.server 8000
# Abre http://localhost:8000

# 4. Push a main (GitHub Actions compila y deploya automáticamente)
git add .
git commit -m "Feature: [describe el cambio]"
git push origin main
```

### Ver progreso

En tu repositorio:
1. **Actions** tab
2. Click en el último workflow
3. Espera a que termine (debería tomar 2-5 min)

---

## 📱 Instalar en tu dispositivo

### Android Chrome
1. Abre https://[tu-usuario].github.io/ilumina/
2. Menú (⋮) → "Instalar app"

### iPhone Safari
1. Abre https://[tu-usuario].github.io/ilumina/
2. Compartir (↗) → "Añadir a inicio"

### Desktop (Chrome/Edge)
1. Abre https://[tu-usuario].github.io/ilumina/
2. Click en icono de instalación (arriba a la derecha)

---

## ✅ Checklist de Configuración

- [ ] Compilaste WASM (`./build_wasm.sh`)
- [ ] Los archivos en `web/` incluyen `ilumina.js` y `ilumina_bg.wasm`
- [ ] Hiciste push a `main`
- [ ] GitHub Actions completó exitosamente
- [ ] Habilitaste GitHub Pages (source: GitHub Actions)
- [ ] Puedes acceder a la URL en el navegador
- [ ] Service Worker se registró (abre DevTools → Application)

---

## 🆘 Troubleshooting

### "GitHub Actions falló"
- Ve a Actions tab
- Click en el workflow fallido
- Lee los logs (Build step)
- Usualmente es falta de espacio o dependencias

### "Compilación local falla"
```bash
# Instala el target
rustup target add wasm32-unknown-unknown

# Limpia caché
cargo clean

# Reiniciar build
./build_wasm.sh
```

### "Service Worker no funciona"
- Debe estar en HTTPS (GitHub Pages = automático)
- O localhost (dev local)
- Si es otro dominio, configurar CORS

### "WASM lento"
- Verifica que compilaste en release mode
- Usa `wasm-opt` para optimizar
- Revisa que no hay debug_symbols habilitados

---

## 📚 Más información

- Guía completa: [PWA_GUIDE.md](./PWA_GUIDE.md)
- Documentación egui web: https://github.com/emilk/egui/wiki/Using-eframe-for-Web
- Rust + WASM: https://rustwasm.org/

¡Listo! 🎉 Tu PWA está en la web. Comparte el link y ¡que disfruten dibujando!
