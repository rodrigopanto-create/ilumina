# 🎨 Ilumina – Aplicación de Dibujo para Niños (5+ años)

Una aplicación de escritorio nativa en Rust diseñada para niños pequeños, enfocada en **máxima simplicidad**, 
**respuesta inmediata** y **tolerancia a errores**.

## ✨ Características

- 🎨 **Paleta de colores vibrantes**: 8-10 colores con alto contraste
- 🖌️ **Herramientas básicas**: Pincel, goma, relleno (bucket fill), selector de color
- ↶ **Deshacer rápido**: Sin frustración, sin límites aparentes
- 💾 **Guardar PNG**: Guarda automáticamente en carpeta `outputs/`
- 📱 **UI sin texto**: Botones gigantes con iconos claros
- 🔊 **Retroalimentación audio-visual**: Efectos sonoros ligeros (opcional)
- ⚡ **Respuesta instantánea**: < 50 ms latencia entre entrada y salida

## 🚀 Inicio Rápido

### Requisitos
- Rust 1.70+ ([instalar](https://rustup.rs/))
- Linux, macOS o Windows

### Compilar y Ejecutar

```bash
# Clonar o descargar el proyecto
cd ilumina

# Compilar en modo release (optimizado)
cargo build --release

# Ejecutar
./target/release/ilumina
```

### Compilación en desarrollo (rápida, no optimizada)
```bash
cargo run
```

## 📖 Uso

| Acción | Resultado |
|--------|-----------|
| **Clic en color** | Cambiar color del pincel |
| **Clic + arrastrar en lienzo** | Dibujar |
| **Selector "🎨"** | Activar pincel |
| **Selector "🧹"** | Activar goma |
| **Selector "🪣"** | Activar relleno (clic en área) |
| **Botón "↶"** | Deshacer último trazo |
| **Botón "🗑️"** | Limpiar lienzo (nueva lámina) |
| **Botón "💾"** | Guardar dibujo como PNG |

## 📁 Estructura del Proyecto

```
ilumina/
├── Cargo.toml              # Dependencias y configuración
├── src/
│   ├── main.rs             # Punto de entrada
│   ├── lib.rs              # Módulos públicos
│   ├── app.rs              # Struct principal de la app
│   ├── canvas.rs           # Gestión del lienzo (buffer RGBA)
│   ├── history.rs          # Pila de deshacer/rehacer
│   ├── tools.rs            # Definición de herramientas
│   ├── palette.rs          # Colores predefinidos
│   └── flood_fill.rs       # Algoritmo de relleno
├── assets/                 # Iconos, sonidos (futuro)
├── outputs/                # Dibujos guardados (generado en runtime)
├── agents.md               # Plan de desarrollo detallado
└── README.md               # Este archivo
```

## 🛠️ Desarrollo

### Ver plan completo de fases
Consulta [**agents.md**](agents.md) para el roadmap detallado con 9 fases de desarrollo.

### Correr tests
```bash
cargo test
```

### Lint y formato
```bash
cargo clippy
cargo fmt
```

## 🎯 Hitos Principales

| Fase | Descripción | Estado |
|------|-------------|--------|
| 1 | Proyecto inicializado | ⏳ |
| 2 | Modelo de estado | ⏳ |
| 3 | Lienzo interactivo | ⏳ |
| 4 | Paleta de colores | ⏳ |
| 5 | Herramientas | ⏳ |
| 6 | Undo/Redo | ⏳ |
| 7 | UI completa | ⏳ |
| 8 | Pulido y efectos | ⏳ |
| 9 | Validación y distribución | ⏳ |

## 🎨 Stack Técnico

| Aspecto | Librería |
|--------|----------|
| UI / Ventana | `eframe` + `egui` |
| Renderizado 2D | `egui::ColorImage` |
| Imágenes (I/O) | `image` |
| Sonidos | `rodio` (opcional) |
| Iconografía | Mapa de bits embebido |

## 📋 Requisitos de Usabilidad

✅ Botones **≥ 60x60 px**  
✅ Colores de **alto contraste**  
✅ **Sin texto** en la UI principal  
✅ **Sin menúes anidados**  
✅ Respuesta **< 50 ms**  
✅ Deshacer **instantáneo**  
✅ **Sin diálogos de confirmación** frustrantes  

## 🤝 Contribuciones

Este proyecto se desarrolla en fases. Consulta [agents.md](agents.md) para sugerir o implementar mejoras.

## 📝 Licencia

(Por definir)

---

**Hecho con ❤️ para niños pequeños que aman dibujar.**
