# 🚀 Ilumina – Guía de Lanzamiento Rápido

## ¿Qué es Ilumina?

**Ilumina** es una aplicación de dibujo diseñada para niños de 5+ años con:
- 🎨 Interfaz gigante y colorida (sin texto complejo)
- ⚡ Respuesta inmediata (< 50 ms de latencia)
- ↶ Deshacer rápido y fácil
- 💾 Guardar dibujos automáticamente en PNG

---

## 🏃 Inicio en 2 Minutos

### Requisitos
- **Rust 1.70+**: Instala desde [rustup.rs](https://rustup.rs/)
- **Linux, macOS o Windows**

### Compilar y Ejecutar

```bash
# Ir al directorio del proyecto
cd /home/rodrigo/ilumina

# Compilar en modo desarrollo (rápido, 1-2 minutos)
cargo run

# O compilar optimizado para producción (3-5 minutos)
cargo build --release
./target/release/ilumina
```

---

## 🎮 Cómo Usar

| Acción | Resultado |
|--------|-----------|
| **Clic botón color** | Cambiar color del pincel |
| **Clic + arrastrar en lienzo** | Dibujar *(próximamente)* |
| **Botón 🎨** | Activar pincel |
| **Botón 🧹** | Activar goma |
| **Botón 🪣** | Activar relleno (clic en área) |
| **Botón ↶** | Deshacer último trazo |
| **Botón 🗑️** | Limpiar lienzo (nueva lámina) |
| **Botón 💾** | Guardar dibujo como PNG |
| **Ctrl+Z** | Deshacer rápido (teclado) |

---

## 📁 Dónde Encontrar los Dibujos

Los dibujos guardados se almacenan automáticamente en:
```
outputs/
├── ilumina_1234567890.png
├── ilumina_1234567891.png
└── ...
```

Puedes abrir cualquier PNG con tu editor de fotos favorito.

---

## 🧪 Verificar que Todo Funciona

```bash
# Ejecutar todas las pruebas unitarias
cargo test

# Ver si compila sin errores
cargo check
```

**Resultado esperado**: ✅ 21 tests pasan, 0 errores

---

## 📖 Documentación

- **[README.md](README.md)** – Descripción general
- **[agents.md](agents.md)** – Plan de desarrollo detallado (9 fases)
- **[ARCHITECTURE.md](ARCHITECTURE.md)** – Detalles técnicos de módulos
- **[PROGRESS.md](PROGRESS.md)** – Estado actual del proyecto

---

## ⚙️ Estado Actual

**Fase completada**: 3/9 (MVP Base)

✅ **Listo**:
- Estructura del proyecto
- Módulos de lógica (canvas, paleta, herramientas, historial, relleno)
- Tests unitarios
- Guardado de PNG

⏳ **En progreso**:
- Renderizado interactivo en UI
- Entrada del puntero (clicks y drag)
- Trazo continuo

🔜 **Próximo**:
- Interfaz completa con colores
- Todas las herramientas funcionales
- Efectos visuales y de sonido

---

## 🐛 Reportar Problemas

Si encuentras un error:
1. Revisa que tengas Rust 1.70+: `rustc --version`
2. Intenta limpiar la caché: `cargo clean && cargo build`
3. Verifica que `outputs/` existe: `mkdir -p outputs/`

---

## 🎓 Stack Técnico

| Aspecto | Librería |
|--------|----------|
| Ventana y UI | egui + eframe |
| Renderizado 2D | egui ColorImage |
| Imágenes (I/O) | image crate |
| Lenguaje | Rust 2021 edition |

---

## 🎨 Inspiración del Diseño

- Paleta de colores: Alto contraste WCAG 2.0
- Botones: ≥ 60×60 px para dedos de niños pequeños
- Sin menus anidados, sin diálogos de confirmación
- Respuesta inmediata en cada acción

---

**¡A dibujar! 🖌️✨**

Hecho con ❤️ para niños que aman crear.
