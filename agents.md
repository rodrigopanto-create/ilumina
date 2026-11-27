# Ilumina: Aplicación de Dibujo para Niños (5+ años)

## Descripción General

**Ilumina** es una aplicación de escritorio nativa en Rust diseñada con máxima simplicidad para niños pequeños. 
Interfaz sin texto complejo, botones enormes con iconos claros, colores vivos, respuesta inmediata y tolerancia 
a errores (deshacer rápido sin frustración).

---

## Stack Técnico Elegido

| Componente | Librería Rust | Razón |
|-----------|---------------|-------|
| **UI / Ventana** | `eframe` + `egui` | Renderizado inmediato, diseño responsive, widgets customizables |
| **Canvas 2D** | `egui::ColorImage` + `TextureHandle` | Actualización eficiente de píxeles, integración con egui |
| **Imágenes (I/O)** | `image` crate | Cargar/guardar PNG, manipular buffers RGBA |
| **Relleno (Flood Fill)** | Algoritmo scanline custom | Anti-halos, respeta contornos oscuros |
| **Trazos continuos** | Interpolación lineal entre puntos | Suavidad incluso con movimientos rápidos del puntero |
| **Historial Undo** | Pila de snapshots (buffer RGBA) | Límite de memoria controlado (~50 MB) |
| **Sonidos (opcional)** | `rodio` | Efectos cortos al cambiar color, rellenar, guardar |
| **Iconografía (opcional)** | Mapa de bits 32x32 embebido | Pinceles, cubeta, goma, etc. en color |

---

## Fases de Desarrollo

### Fase 1: Inicialización del Proyecto

**Objetivo**: Crear estructura base con dependencias, gestión de caché de dependencias y validación de compilación.

**Tareas**:
1. `cargo init --name ilumina` (binario)
2. Agregar a `Cargo.toml`:
   - `eframe = "0.27"`, `egui = "0.27"`
   - `image = "0.24"`
   - `rodio = "0.18"` (opcional, comentado por defecto)
3. Crear estructura base de carpetas:
   - `src/` (main.rs, lib.rs)
   - `assets/` (iconos, sonidos futuros)
   - `outputs/` (dibujos guardados)
4. Compilar y verificar `cargo build --release`

**Dependencias**:
- Ninguna (es el inicio)

**Entrega**:
- Proyecto compilable, ventana vacía con eframe

---

### Fase 2: Modelo de Estado del Lienzo

**Objetivo**: Definir estructuras de datos para el lienzo, herramientas, colores e historial.

**Tareas**:
1. Crear módulo `src/canvas.rs`:
   - `struct Canvas`: buffer RGBA, dimensiones, zoom
   - `struct ToolState`: herramienta activa (Brush, Bucket, Eraser, etc.)
   - `struct PaletteColor`: 8-10 colores predefinidos (rojo, amarillo, azul, verde, etc.)
   - `enum HistoryEntry`: snapshots (Vec<u8> comprimido opcional)
2. Crear `src/history.rs`:
   - `struct UndoStack`: Vec de snapshots con límite (máx. 50)
   - Métodos: `push()`, `undo()`, `redo()`, `clear()`
3. Crear `src/app.rs`:
   - `struct AppState`: canvas, paleta, herramienta, historial, coordenadas del puntero
   - Métodos iniciales: `new()`, `reset()`

**Dependencias**:
- Fase 1

**Entrega**:
- Módulos compilables, pruebas unitarias para historial

---

### Fase 3: Lienzo Interactivo Base

**Objetivo**: Renderizar un lienzo blanco, capturar entrada del puntero, dibujar píxeles simples.

**Tareas**:
1. En `src/app.rs`:
   - Implementar `eframe::App` trait
   - Crear `ColorImage` (buffer RGBA en memoria)
   - Crear `TextureHandle` para renderizado en egui
   - En `update()`: detectar posición del puntero, evento de click/drag
2. Implementar trazo básico:
   - Cuando botón izquierdo presionado: interpolar línea desde última posición hasta actual
   - Dibujar círculos de radio fijo (pincel) en cada punto interpolado
   - Actualizar `ColorImage` y texturehandle
3. UI mínima en egui:
   - `ui.image()` para mostrar el lienzo como textura
   - Área central 90% de la ventana

**Dependencias**:
- Fase 2

**Entrega**:
- Aplicación con lienzo blanco, trazo continuo (sin rellenos ni goma)

---

### Fase 4: Paleta de Colores (UI)

**Objetivo**: Implementar selector de colores con 8-10 colores grandes, visualmente accesibles.

**Tareas**:
1. Definir paleta hardcodeada en `src/palette.rs`:
   - Rojo (#FF0000), Amarillo (#FFFF00), Azul (#0066FF), Verde (#00CC00)
   - Rosa (#FF66FF), Naranja (#FF9900), Cian (#00FFFF), Morado (#9933FF)
   - Negro (#000000), Blanco (#FFFFFF)
2. En `src/app.rs`, crear barra lateral izquierda:
   - Botones de 60x60 px (eframe::egui::Button + background color)
   - Mostrar color actual con borde destacado
   - `on_click()`: cambiar `AppState::current_color`
   - (Opcional) Reproducir sonido corto
3. Verificar alto contraste en combinaciones (texto blanco/negro si es necesario más adelante)

**Dependencias**:
- Fase 3

**Entrega**:
- Selector de color funcional, cambio inmediato de color de trazo

---

### Fase 5: Herramientas (Pincel, Goma, Cubeta)

**Objetivo**: Implementar múltiples herramientas de dibujo con UI de selección.

**Tareas**:
1. En `src/tools.rs`:
   - `enum Tool`: `Brush`, `Eraser`, `Bucket`, `Picker`
   - Struct para cada herramienta con parámetros (radio, tolerancia, etc.)
2. Implementar **Eraser**:
   - Pinta píxeles en blanco (#FFFFFF) o transparencia
   - Mismo tamaño de pincel que Brush
3. Implementar **Bucket Fill** (relleno de áreas):
   - Algoritmo de flood fill con tolerancia RGB (p.ej., ±30 en cada canal)
   - En `src/flood_fill.rs`: `fn flood_fill(buffer: &mut Vec<u8>, x: i32, y: i32, fill_color: Color, tolerance: u8)`
   - Usar scanline para eficiencia
   - **Anti-halos**: verificar bordes oscuros, no rellenar píxeles adyacentes a contornos
4. UI: Barra superior o lateral derecha con botones grandes (60x60) para cada herramienta
   - Iconos embebidos (o placeholders "🎨", "🧹", "🪣")
   - Herramienta activa con borde destacado

**Dependencias**:
- Fase 4

**Entrega**:
- Tres herramientas funcionales, selector visual de herramienta activa

---

### Fase 6: Historial Undo/Redo

**Objetivo**: Implementar deshacer/rehacer sin frustración.

**Tareas**:
1. En `src/history.rs`:
   - Al dibujar (cada trazo completo o cada N milisegundos), capturar snapshot del buffer
   - Almacenar en Vec con límite (máx. 50 estados, ~1-2 MB por snapshot con compresión optativa)
   - `undo()`: restaurar snapshot anterior, mover índice hacia atrás
   - `redo()`: restaurar snapshot siguiente
2. Lógica en `src/app.rs::update()`:
   - Detectar tecla Z (Ctrl+Z) o botón "Deshacer"
   - Llamar a `history.undo()`, recargar buffer en `ColorImage`
3. Botón **Deshacer** (100x60) en barra superior/inferior
   - Deshabilitado (gris) si no hay historial
4. (Opcional) Botón **Rehacer** con misma lógica

**Dependencias**:
- Fase 5

**Entrega**:
- Undo funcional, visibilidad clara de estado disponible/no disponible

---

### Fase 7: Controles Principales (UI Completa)

**Objetivo**: Integrar todos los botones principales de forma accesible para un niño.

**Tareas**:
1. Diseño de UI:
   - **Lienzo**: centro 80% de la ventana
   - **Colores**: columna izquierda, 8 botones grandes (60x60) + espacio
   - **Herramientas**: columna derecha o barra superior, 4 botones (60x60)
   - **Acciones**: barra inferior, botones grandes
     - 🗑️ **Limpiar** (Nueva lámina)
     - ↶ **Deshacer**
     - 💾 **Guardar PNG**
2. Implementar evento de click en lienzo:
   - Validar que se hace clic dentro del área de dibujo (no en botones)
3. Implementar **Guardar PNG**:
   - Usar crate `image`:
     ```rust
     image::save_buffer("outputs/drawing_TIMESTAMP.png", &buffer, 
                        width, height, image::ColorType::Rgba8)?
     ```
   - Crear carpeta `outputs/` si no existe
   - (Opcional) Reproducir sonido de "guardado"

**Dependencias**:
- Fase 6

**Entrega**:
- Interfaz completa y funcional, dibujo persistente

---

### Fase 8: Pulido y Efectos

**Objetivo**: Retroalimentación visual/sonora, transiciones suaves, tolerancia a errores mejorada.

**Tareas**:
1. Efectos visuales:
   - Animación de parpadeo al cambiar color (breve cambio de tamaño del botón)
   - Cursor customizado (círculo del tamaño del pincel actual)
   - Ligera sombra en botones al presionar
2. Efectos de sonido (opcional, con `rodio`):
   - `assets/color_change.wav` (~100ms)
   - `assets/fill.wav` (~50ms)
   - `assets/save.wav` (~100ms)
   - Control de volumen bajo (niños sensibles al ruido)
3. Tolerancia mejorada:
   - Validar que el flood fill no abandona la imagen
   - Límite de recursión/iteraciones para evitar cuelgues
   - Detectar acciones duplicadas rápidas (debounce)
4. Pruebas de usabilidad:
   - Compilar en modo release
   - Verificar latencia (< 50 ms entre entrada y salida)

**Dependencias**:
- Fase 7

**Entrega**:
- Aplicación pulida, lista para pruebas informales

---

### Fase 9: Validación y Documentación

**Objetivo**: Garantizar calidad, documentar para mantenimiento futuro.

**Tareas**:
1. Pruebas:
   - `cargo test` para modules (historial, flood fill, canvas)
   - Prueba manual: dibujar, cambiar colores, rellenar, deshacer, guardar
   - Verificar que no hay leaks de memoria o panics
2. Documentación:
   - Comentarios en funciones públicas (/// docs)
   - `README.md`: instrucciones de compilación y uso
   - `ARCHITECTURE.md`: explicación del flujo (opcional)
3. Compilación final:
   - `cargo build --release`
   - Verificar tamaño (idealmente < 20 MB con todas las deps)
4. Empaquetado (opcional):
   - Script de instalación o AppImage para Linux/Windows

**Dependencias**:
- Fase 8

**Entrega**:
- Binario compilado, documentación completa, listo para distribución

---

## Prioridades y Criterios de Éxito

### MVP (Mínimo Viable, Fase 3-4)
- [ ] Lienzo blanco, trazo continuo
- [ ] Selector de color (8 colores)
- [ ] Compilación sin errores

### Core (Fase 5-6)
- [ ] Goma (eraser)
- [ ] Relleno (bucket fill) sin halos
- [ ] Deshacer (undo)
- [ ] Guardar PNG

### Polish (Fase 7-8)
- [ ] UI responsiva, botones accesibles
- [ ] Efectos visuales/sonoros
- [ ] Validación de entrada

### Distribución (Fase 9)
- [ ] Binario release compilado
- [ ] Documentación de usuario
- [ ] Carpeta `outputs/` para dibujos guardados

---

## Checklist de Hitos

- [ ] **Hito 1**: Proyecto inicializado, ventana vacía
- [ ] **Hito 2**: Modelo de estado definido y compilable
- [ ] **Hito 3**: Lienzo interactivo con trazo continuo
- [ ] **Hito 4**: Paleta de colores integrada
- [ ] **Hito 5**: Herramientas (brush, eraser, bucket) funcionales
- [ ] **Hito 6**: Undo/redo operacional
- [ ] **Hito 7**: UI completa, todas las acciones disponibles
- [ ] **Hito 8**: Efectos visuales/sonoros agregados
- [ ] **Hito 9**: Tests, documentación, binario release entregable

---

## Notas Técnicas Importantes

### Tolerancia a Errores (Flood Fill)
- Usar máscara de visita para evitar revisitar píxeles
- Comprobar bordes oscuros (p. ej., si pixel actual tiene diferencia > 50 en luminancia con vecino)
- Nunca rellenar más allá de los límites de la imagen

### Interpolación de Trazos
```rust
// Pseudocódigo: dibujar línea suave entre A y B
fn draw_line(buffer: &mut Vec<u8>, x0: i32, y0: i32, x1: i32, y1: i32, color: Color, radius: i32) {
    let steps = max(abs(x1 - x0), abs(y1 - y0));
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (x0 as f32 + (x1 as f32 - x0 as f32) * t).round() as i32;
        let y = (y0 as f32 + (y1 as f32 - y0 as f32) * t).round() as i32;
        draw_circle(buffer, x, y, radius, color);
    }
}
```

### Memoria y Límites
- Canvas: 1024x768 × 4 bytes (RGBA) ≈ 3.1 MB por snapshot
- Historial: 50 snapshots máximo ≈ 155 MB en caso extremo (aceptable para desktop moderno)
- Consideración: compresión opcional (zstd o LZ4) para snapshots antiguos

### Distribución
- Binario standalone (sin dependencias de runtime externas salvo libs del SO)
- Incluir carpeta de ejemplo con dibujos de demostración
- Instrucciones de instalación simples (descargar + descomprimir + ejecutar)

---

## Recursos y Inspiración

- **egui demo**: https://github.com/emilk/egui/tree/master/examples
- **Flood fill referencia**: https://en.wikipedia.org/wiki/Flood_fill
- **Paleta de colores accesibles**: WCAG 2.0 (Alto contraste)
- **UX para niños**: Botones > 50x50 px, retroalimentación inmediata, sin menúes anidados

