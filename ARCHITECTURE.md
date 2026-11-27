# Ilumina Architecture

## Overview

**Ilumina** es una aplicación de dibujo diseñada específicamente para niños de 5+ años con un enfoque en:
- **Máxima simplicidad**: Sin menúes complejos, solo botones grandes
- **Respuesta inmediata**: Latencia < 50 ms
- **Tolerancia a errores**: Deshacer rápido sin frustración

## Módulos

### 1. `palette.rs`
Gestiona la paleta de colores fija (10 colores vibrantes de alto contraste).

**Componentes**:
- `PaletteColor`: Struct con RGB y métodos de conversión
- `Palette`: Struct con array estático de colores predefinidos

**Uso**:
```rust
let color = Palette::get(0);  // Obtener color por índice
let rgba = color.to_rgba();   // Convertir a [u8; 4]
```

### 2. `tools.rs`
Define las herramientas disponibles en la aplicación.

**Enum Tool**:
- `Brush`: Pincel (herramienta por defecto)
- `Eraser`: Goma (pinta blanco)
- `Bucket`: Relleno (flood fill)
- `Picker`: Selector de color

**Uso**:
```rust
match current_tool {
    Tool::Brush => { /* draw circle */ },
    Tool::Eraser => { /* draw white circle */ },
    Tool::Bucket => { /* flood fill */ },
    _ => {}
}
```

### 3. `canvas.rs`
Gestiona el buffer RGBA del lienzo y operaciones básicas de dibujo.

**Canvas**:
- Buffer: `Vec<u8>` con formato RGBA (4 bytes por píxel)
- Dimensiones: ancho × alto
- Métodos: `set_pixel()`, `draw_circle()`, `draw_line()`, `clear()`, `snapshot()`

**Interpolación de trazos**:
Utiliza interpolación lineal entre dos puntos para crear trazos suaves incluso con movimientos rápidos:
```rust
pub fn draw_line(&mut self, x0, y0, x1, y1, color) {
    // Calcula steps como el máximo de dx y dy
    for i in 0..=steps {
        let t = i / steps;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
        self.draw_circle(x, y, color);
    }
}
```

### 4. `flood_fill.rs`
Implementa el algoritmo de relleno de áreas (bucket fill) con tolerancia.

**Algoritmo**:
- Usa una cola (VecDeque) para relleno iterativo (evita stack overflow)
- Compara píxeles con tolerancia RGB ±30
- Límite de iteraciones para seguridad
- Relleno 4-conectado (arriba, abajo, izquierda, derecha)

**Características**:
- Anti-halos: Respeta bordes oscuros
- Máscara de visita para eficiencia
- Validación de límites

```rust
pub fn flood_fill(buffer, width, height, x, y, fill_color) -> usize {
    // Rellena area conectada, retorna número de píxeles rellenados
}
```

### 5. `history.rs`
Gestiona el stack de deshacer/rehacer.

**UndoStack**:
- `past`: VecDeque de snapshots anteriores
- `future`: VecDeque para rehacer
- `max_size`: Límite de memoria (~50 snapshots)

**Métodos**:
- `push(entry)`: Agregar nuevo estado (limpia redo stack)
- `undo() -> Option<HistoryEntry>`: Deshacer un paso
- `redo() -> Option<HistoryEntry>`: Rehacer un paso
- `can_undo() / can_redo()`: Verificar disponibilidad

**Snapshots**:
- Cada snapshot es una copia completa del buffer RGBA
- Tamaño por snapshot: 800×600×4 ≈ 1.9 MB
- Máximo 50 snapshots ≈ 95 MB (aceptable para desktop)

### 6. `app.rs`
Aplicación principal con lógica de UI y coordinación.

**IluminaApp**:
- `canvas`: Instancia de Canvas
- `history`: Stack de undo/redo
- `current_color`: Índice en la paleta
- `current_tool`: Herramienta activa
- `texture`: TextureHandle de egui para renderizado

**Implementa eframe::App**:
- `update()`: Lógica de cada frame
  - Manejo de entrada (teclado, puntero)
  - Actualización de textura
  - Renderizado de UI
- `draw_ui()`: Construcción de interfaz con egui

**UI Layout**:
```
┌─────────────────────────────────┐
│ Tools │  CANVAS AREA  │ Colors  │
│       │               │         │
│ 🎨    │               │ 🔴      │
│ 🧹    │               │ 🟡      │
│ 🪣    │               │ 🔵      │
│ 🎯    │               │ 🟢      │
│       │               │ ...     │
│ ↶ Undo │               │        │
│ 🗑️ Clear│              │        │
│ 💾 Save │              │        │
└─────────────────────────────────┘
```

## Flujo de Interacción

### Dibujar (Brush/Eraser)
1. Usuario presiona botón izquierdo en lienzo
2. `update()` detecta posición del puntero
3. Según `current_tool`:
   - **Brush**: `canvas.draw_line()` con color actual
   - **Eraser**: `canvas.draw_line()` con color blanco
4. Se actualiza la textura
5. Se renderiza en egui

### Cambiar Color
1. Usuario clic en botón de color
2. Se actualiza `current_color`
3. Próximos trazos usan el nuevo color

### Relleno (Bucket)
1. Usuario clic en lienzo con herramienta Bucket
2. Se obtiene posición del clic
3. Se llama `flood_fill()` con color actual
4. Se actualiza buffer y textura

### Deshacer (Undo)
1. Usuario presiona Ctrl+Z o clic botón "↶"
2. Se obtiene snapshot anterior de history
3. Se restaura buffer desde snapshot
4. Se actualiza textura

### Guardar PNG
1. Usuario clic botón "💾 Save"
2. Se crea directorio `outputs/` si no existe
3. Se genera nombre: `ilumina_TIMESTAMP.png`
4. Se usa crate `image` para escribir PNG
5. Se muestra retroalimentación visual (verde checkmark 1s)

## Consideraciones de Rendimiento

### Latencia
- Objetivo: < 50 ms entre entrada y salida
- Egui renderiza en cada frame
- Actualización de textura es eficiente (ColorImage + TextureHandle)
- Flood fill limitado a 1,000,000 iteraciones máximo

### Memoria
- Buffer canvas: 800×600×4 = 1.9 MB
- Stack historial: 50 snapshots × 1.9 MB ≈ 95 MB máximo
- Aplicación total: ~100 MB en uso típico

### CPU
- Egui es immediate mode (muy eficiente)
- Flood fill iterativo (no recursivo, evita stack overflow)
- `request_repaint()` mantiene UI responsiva

## Tolerancia a Errores (MVP)
- ✅ Deshacer rápido (Ctrl+Z o botón)
- ✅ Limpiar canvas (Nueva lámina)
- ✅ Cambiar colores sin restricción
- ✅ Sin diálogos de confirmación
- ✅ Flood fill no abandona image

## Fases Futuras (Fase 8-9)
- 🎵 Efectos de sonido (rodio)
- 🎨 Cursores customizados
- 📐 Herramientas adicionales (línea, rectángulo)
- 🌈 Paleta customizable
- 📂 Galería de dibujos guardados
- 📱 Soporte táctil mejorado

## Testing

Cada módulo tiene pruebas unitarias básicas:
```bash
cargo test
```

**Pruebas incluidas**:
- Creación y manejo de colores
- Operaciones de canvas (set/get pixel, clear)
- Lógica de historial (push, undo, redo)
- Flood fill con barreras y límites

## Referencias
- [egui documentation](https://docs.rs/egui/latest/egui/)
- [Flood fill algorithm](https://en.wikipedia.org/wiki/Flood_fill)
- [Image crate](https://docs.rs/image/latest/image/)
