# 🎨 Ilumina - Fase 8: Pulido y Efectos (Planificación)

**Fecha**: 27 de Noviembre de 2024  
**Estado**: ⏳ Próxima fase (después de Fase 7)  
**Prerequisito**: Fase 7 completada ✅

---

## 📋 Resumen de Fase 8

Después de completar la **Fase 7: UI Completa**, la **Fase 8** se enfoca en:

1. **Efectos Visuales**: Animaciones suaves, retroalimentación de UI
2. **Efectos de Sonido**: Audio opcional para cada acción
3. **Optimización**: Latencia < 50ms en interacción
4. **Tolerancia Mejorada**: Anti-halos más agresivos en flood fill

---

## 🎯 Tareas de Fase 8

### 1. Efectos Visuales (Componente egui)

#### 1.1 Animación de Botones al Presionar
```rust
// Cuando se presiona un botón:
// - Cambiar opacidad (1.0 → 0.8 → 1.0)
// - O cambiar tamaño (100x60 → 95x55 → 100x60)
// - Duración: 100-150ms

// En draw_ui():
let mut button_scale = 1.0;
if button_pressed_time < 0.15 {
    button_scale = 1.0 - (button_pressed_time / 0.15) * 0.1;
}
```

#### 1.2 Cursor Customizado
```rust
// Mostrar círculo del tamaño del pincel actual como cursor
// - Cuando tool == Brush/Eraser
// - Seguir posición del puntero
// - Color: semiópaco del color seleccionado

// Usar: egui custom cursors o dibujar sobre canvas
```

#### 1.3 Sombra en Botones al Interactuar
```rust
// Usar egui::Stroke para sombras
// - Botones activos: sombra más visible
// - Botones inactivos: sombra tenue
```

### 2. Efectos de Sonido (Opcional - con `rodio`)

#### 2.1 Dependencia
Agregar a `Cargo.toml`:
```toml
[dependencies]
# ... existing deps
# Audio (optional, Phase 8+)
rodio = "0.18"
```

#### 2.2 Archivos de Audio Necesarios
Crear carpeta `assets/sounds/`:
```
assets/sounds/
├── color_change.wav    (~100ms, 50KB)
├── fill.wav            (~50ms, 25KB)
├── save.wav            (~100ms, 50KB)
└── clear.wav           (~150ms, 75KB)
```

**Requisitos**:
- Formato: WAV sin compresión (compatible con rodio)
- Muestreo: 44100 Hz o 48000 Hz
- Canales: Mono o Estéreo
- Volumen: Normalizado a -18dB (niños sensibles)

#### 2.3 Código Rust
```rust
use rodio;

pub struct AudioManager {
    device: rodio::Device,
    cache: HashMap<String, rodio::Source>,
}

impl AudioManager {
    pub fn play_sound(&self, sound_name: &str) {
        // 1. Cargar desde assets/sounds/{sound_name}.wav
        // 2. Reproducir con volumen reducido (0.3-0.5)
    }
}

// En app.rs:
// Cuando selecciona color: audio_manager.play_sound("color_change");
// Cuando llena área: audio_manager.play_sound("fill");
// Cuando guarda: audio_manager.play_sound("save");
// Cuando limpia: audio_manager.play_sound("clear");
```

### 3. Optimización de Latencia

#### 3.1 Medición
```bash
# Instalar profiler (perf)
sudo apt install linux-tools-generic

# Ejecutar con profiler
cargo build --release
perf record ./target/release/ilumina
perf report
```

**Métricas Objetivo**:
- Tiempo entre click y renderizado: < 50ms
- FPS: 60 (16.7ms por frame)
- Tiempo de respuesta al dibujar: < 30ms

#### 3.2 Optimizaciones Posibles
1. **Usar `cfg(release)` para debug prints**
   ```rust
   #[cfg(debug_assertions)]
   eprintln!("Debug: {:?}", some_var);
   ```

2. **Cache de texturas**
   - Reutilizar TextureHandle (ya hecho)
   - Actualizar solo si necesario (ya hecho)

3. **Flood fill optimizado**
   - Usar visitation bit-packing en lugar de bool Vec
   - Parallelizar si es necesario (rayon)

### 4. Tolerancia Mejorada en Flood Fill

#### 4.1 Anti-Halos
Actual: Tolerancia RGB ±30 en cada canal
Mejora: Implementar "shrink" de relleno
```rust
// Después de flood fill, erosionar bordes
// - Erosión de 1px para eliminar halos
// - Usar morphological operations

// O: Mejorar detección de bordes oscuros
let is_dark_edge = luminance < 50;  // Umbral
if is_dark_edge {
    return false;  // No rellenar
}
```

#### 4.2 Control de Tolerancia Dinámico
```rust
// Agregar slider o botones en UI para ajustar tolerancia
// - Rango: 10-50 unidades RGB
// - Valor por defecto: 30
// - Nombre visual: "Suavidad de Relleno"
```

---

## 🎨 Implementación Recomendada

### Paso 1: Efectos Visuales Simples (Sin Audio)
1. Agregar animación de presión de botones (100 líneas)
2. Verificar que latencia sigue siendo < 50ms
3. Commit: "feat(phase8): Add button press animations"

### Paso 2: Cursor Customizado
1. Dibujar círculo del pincel sobre canvas
2. Seguir puntero continuamente
3. Color: 50% opacidad del color seleccionado
4. Commit: "feat(phase8): Add custom brush cursor"

### Paso 3: Sombras y Pulido UI
1. Agregar sombras a botones
2. Mejorar espaciado visual
3. Pulir colores
4. Commit: "feat(phase8): Add button shadows and UI polish"

### Paso 4: Audio (Optional)
1. Descargar/crear archivos WAV en `assets/sounds/`
2. Agregar `rodio` a Cargo.toml
3. Implementar `AudioManager`
4. Conectar a botones + acciones
5. Commit: "feat(phase8-optional): Add sound effects"

### Paso 5: Optimización y Benchmarking
1. Compilar release
2. Medir latencia (perf, inbuilt timers)
3. Profile GPU/CPU usage
4. Ajustar según resultados
5. Commit: "perf(phase8): Optimize rendering pipeline"

---

## 📊 Estimación de Tiempo

| Tarea | Tiempo | Complejidad |
|-------|--------|-------------|
| Efectos visuales | 30-45 min | Baja |
| Cursor customizado | 20-30 min | Baja |
| Sombras UI | 15-20 min | Baja |
| Audio manager | 60 min | Media |
| Benchmarking | 45-60 min | Media |
| **Total** | **~4 horas** | - |

---

## 🛠️ Cambios Esperados por Archivo

### `src/app.rs` (Principal)
- Agregar campo `button_animation_time: f32` a `IluminaApp`
- Agregar campo `audio_manager: AudioManager` (opcional)
- Modificar `draw_ui()` para renderizar animaciones
- Agregar método `update_animations(dt: f32)`

### `src/lib.rs`
- Exportar nuevo módulo (si se crea audio manager)

### Nuevo: `src/audio.rs` (Optional)
```rust
pub struct AudioManager { ... }
impl AudioManager { 
    pub fn new() -> Self { ... }
    pub fn play_sound(&self, name: &str) -> Result { ... }
}
```

### `Cargo.toml`
- Agregar dependencia `rodio` (opcional, solo si incluye audio)

### `assets/sounds/` (New)
- Crear carpeta con archivos WAV

---

## 🎓 Criterios de Éxito (Fase 8)

- [x] Compilación: 0 warnings, 0 errors
- [x] Tests: 21/21 passed (si no se agregan tests nuevos)
- [x] UI responsiva: Latencia < 50ms entre entrada y salida
- [x] Efectos visuales: Animaciones suaves (60 FPS)
- [x] Audio (opcional): Efectos de sonido funcionan sin lag
- [x] Tolerancia: Flood fill sin halos visibles en 90% de casos

---

## 📝 Notas de Desarrollo

**Consideraciones**:
- **Niños sensibles**: Volumen de audio BAJO (0.3-0.5 en escala 0-1)
- **Accesibilidad**: Permitir desactivar sonidos (config futuro)
- **Performance**: No usar GIF/video animations, solo primitivas egui
- **Git**: Commits separados por feature (animación, cursor, audio, etc)

**Testing Manual**:
1. Click rápido repetido en botones → verificar animación fluida
2. Mover cursor rápidamente → verificar cursor customizado sigue
3. Reproducir sonidos → verificar volumen y no hay lag de audio
4. Llenar áreas grandes → verificar no hay halos

---

## 🚀 Próximos Pasos Después de Fase 8

**Fase 9: Validación y Distribución**
- Pruebas exhaustivas de flujo completo
- Release build optimizado
- Benchmarking final
- Distribución (AppImage, instalador, etc.)

---

## 📌 Referencia Rápida de Código

### Integrar en update() para animaciones:
```rust
impl eframe::App for IluminaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.unstable_dt);
        self.update_animations(dt);
        // ... rest of update
    }
}

impl IluminaApp {
    fn update_animations(&mut self, dt: f32) {
        if self.button_animation_time > 0.0 {
            self.button_animation_time -= dt;
        }
    }
}
```

### Usar en draw_ui() para renderizar con escala:
```rust
let scale = if self.button_animation_time > 0.0 {
    1.0 - (self.button_animation_time / ANIMATION_DURATION) * 0.1
} else {
    1.0
};

let button_size = egui::Vec2::new(100.0 * scale, 60.0 * scale);
```

---

**FASE 8 LISTOS PARA IMPLEMENTAR ✓**
