# Ilumina PWA - Configuración y Despliegue

## 🎨 ¿Qué es Ilumina PWA?

Ilumina ahora es una **Progressive Web Application** compilada a WebAssembly, lista para ser servida desde GitHub Pages. Puedes acceder a ella desde cualquier navegador, en cualquier dispositivo, y funciona offline gracias al Service Worker.

---

## 📋 Requisitos Previos

- **Rust 1.70+** con soporte para `wasm32-unknown-unknown`
- **wasm-bindgen-cli** (se instala automáticamente)
- **GitHub cuenta** con permisos de páginas en el repositorio

---

## 🚀 Compilación Local

### 1. Compilar WASM

```bash
# Compila WASM, genera los bindings y copia la galería a web/imgs/
./build_wasm.sh
```

### 2. Servir localmente (Dev)

```bash
# Con Python 3
cd web
python3 -m http.server 8000

# O con Node.js
npx http-server web
```

Luego abre `http://localhost:8000` en tu navegador.

### 3. Optimización (Opcional)

```bash
# Instalar wasm-opt
npm install -g wasm-opt

# Optimizar el archivo WASM (reduce tamaño ~20%)
wasm-opt -Oz web/ilumina_bg.wasm -o web/ilumina_bg.wasm
```

---

## 🌐 Despliegue en GitHub Pages

### Configuración Automática (GitHub Actions)

El repositorio ya incluye un **workflow automático** (`.github/workflows/deploy-pages.yml`) que:

1. Detecta cambios en la rama `main`
2. Compila el código Rust a WASM
3. Optimiza el WASM
4. Sube los archivos a GitHub Pages
5. Publica en `https://[usuario].github.io/ilumina`

**Lo único que necesitas hacer:**

1. Ir a **Settings → Pages** en tu repositorio
2. Seleccionar **Source: GitHub Actions**
3. Hacer push a `main` (el workflow se ejecuta automáticamente)

---

## 📁 Estructura de Archivos PWA

```
ilumina/
├── web/                          # Archivos servidos en GitHub Pages
│   ├── index.html               # Punto de entrada (HTML5)
│   ├── style.css                # Estilos CSS
│   ├── manifest.json            # Manifest PWA
│   ├── sw.js                    # Service Worker
│   ├── ilumina.js               # JavaScript generado por wasm-bindgen
│   ├── ilumina_bg.wasm          # Binario WebAssembly (generado)
│   └── imgs/                    # Galería copiada por build_wasm.sh
│
├── imgs/                         # Imágenes incluidas en la galería
├── src/                          # Código Rust
│   ├── main.rs                  # Binario de escritorio (native)
│   ├── lib.rs                   # Librería Web (WASM)
│   ├── app.rs                   # Lógica principal
│   └── ...
│
├── .cargo/config.toml            # Configuración de compilación WASM
├── .github/workflows/deploy-pages.yml  # GitHub Actions workflow
└── Cargo.toml                   # Dependencias del proyecto
```

---

## 🛠️ Características PWA

### ✅ Implementado

- **Offline First**: Service Worker cachea assets
- **Installable**: Botón "Instalar" en navegadores soportados
- **Responsive**: Funciona en móviles, tablets y desktop
- **Fast**: WASM se ejecuta a velocidad nativa
- **Manifest**: Información de app personalizada
- **Galería**: Miniaturas seleccionables y controles anterior/siguiente
- **Importar**: Permite añadir imágenes PNG/JPG desde el dispositivo
- **Guardar**: Descarga el dibujo como archivo PNG mediante el navegador
- **Offline**: Las imágenes incluidas se guardan en la caché del Service Worker

### 📋 Manifest.json

Define el comportamiento PWA:
- **Nombre**: Ilumina - Dibuja y Pinta
- **Modo**: `standalone` (sin barra de navegador)
- **Iconos**: SVG embebidos (responsive)
- **Shortcuts**: Acciones rápidas desde el home

---

## 🔍 Service Worker

El archivo `web/sw.js` implementa:

1. **Cache estrategia**: 
   - `.wasm` y assets estáticos: `cache-first`
   - HTML: `network-first`

2. **Offline fallback**: Responde con página en caché si offline

3. **Actualizaciones**: Nueva versión cuando detects cambios

---

## 📝 Variables de Entorno & Configuración

### URLs

```javascript
// En index.html, el start_url del manifest es:
"start_url": "/ilumina/"  // Cambia si la carpeta es diferente
```

Si desplegaste en un subdirectorio diferente, actualiza:

```json
{
  "start_url": "/tu-ruta-aqui/",
  "scope": "/tu-ruta-aqui/"
}
```

---

## 🧪 Testing Local

### Con Python HTTP Server

```bash
cd web
python3 -m http.server 8000
# Abre http://localhost:8000
```

### Validar Service Worker

En **DevTools → Application → Service Workers**, deberías ver:
- Status: `activated and running`
- Scope: `http://localhost:8000/`

### Ver Cache

**DevTools → Application → Cache Storage**, ves los assets cacheados.

---

## 🐛 Troubleshooting

### "No se puede compilar a WASM"

```bash
# Verifica que tienes el target instalado
rustup target list | grep wasm32

# Si no está, instálalo
rustup target add wasm32-unknown-unknown

# Limpia caché de compilación
cargo clean
cargo build --lib --target wasm32-unknown-unknown --release
```

### "Service Worker no se registra"

- El app DEBE estar en HTTPS (o localhost)
- Verifica la consola del navegador (`F12 → Console`)
- Revisa que `sw.js` esté en el mismo directorio que `index.html`

### "WASM no carga"

- Asegúrate de que `ilumina_bg.wasm` está en la carpeta `web/`
- Verifica que `ilumina.js` importa desde la ruta correcta
- Revisa el tamaño del archivo (debe ser >100KB)

---

## 📊 Tamaño de Compilación

Típicamente:
- `ilumina_bg.wasm`: 1.2 - 2.5 MB (antes de gzip)
- Con gzip en servidor: ~400-600 KB
- Tiempo de carga inicial: 1-3 segundos (dependiendo de conexión)

---

## 🔄 Flujo de Desarrollo

### Local (Desktop App)

```bash
# Compilar y ejecutar la versión de escritorio
cargo run --release
```

### Web (PWA en GitHub Pages)

```bash
# 1. Compilar WASM y copiar imágenes de galería
./build_wasm.sh

# 2. Servir localmente desde la carpeta web
cd web && python3 -m http.server 8000

# 3. Push a main (GitHub Actions compila y publica automáticamente)
git push origin main
```

---

## 📱 Instalar como App

### En Android Chrome

1. Abre la app en Chrome
2. Toca ⋮ (menú) → "Instalar app"
3. La app aparece en tu home screen

### En iOS Safari

1. Abre la app en Safari
2. Toca Compartir → "Añadir a inicio"
3. Se guarda como Web Clip

### En Desktop

1. Abre la app en Chrome/Edge
2. Haz clic en el icono de instalación (arriba a la derecha)
3. Se instala como app de escritorio

---

## 🌍 Distribución

La PWA está lista en:
- **URL principal**: `https://[usuario].github.io/ilumina/`
- **Shareable**: Puedes compartir el link directamente
- **Offline**: Funciona sin internet después de la primera visita

---

## 🔐 Seguridad & Privacidad

- **Sin tracking**: No enviamos datos a servidores
- **Dibujos locales**: Se guardan en IndexedDB (opcional)
- **HTTPS**: GitHub Pages proporciona HTTPS gratuito
- **CSP**: Se recomienda añadir Content Security Policy

---

## 🚦 Próximos Pasos

- [ ] Mejorar indicador de carga
- [ ] Añadir soporte para guardado en IndexedDB
- [ ] Implementar sincronización cloud (opcional)
- [ ] Traducir a más idiomas
- [ ] Mejorar performance del flood fill en WASM

---

## 📚 Referencias

- [MDN: Progressive Web Apps](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps)
- [Rust + WASM Book](https://rustwasm.org/)
- [egui web support](https://github.com/emilk/egui/wiki/Using-eframe-for-Web)
- [Service Workers](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API)

---

## 📞 Soporte

¿Problemas? Revisa:
1. Console del navegador (`F12`)
2. Network tab (verifica que assets se cargan)
3. Application tab (Service Worker, Cache)
4. GitHub Actions logs (en repository Actions)

¡Feliz dibujado! 🎨
