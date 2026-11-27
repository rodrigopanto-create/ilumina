# 🚀 Ilumina - Inicio Rápido (60 segundos)

## 1. Compilar y Ejecutar

```bash
cd /home/rodrigo/ilumina
cargo run
```

**Tiempo**: ~5 segundos en debug mode

## 2. Usar la Aplicación

| Acción | Cómo |
|--------|------|
| **Dibujar** | Arrastra el mouse (Pincel activo por defecto) |
| **Cambiar color** | Haz clic en un color en el panel izquierdo |
| **Cambiar herramienta** | Haz clic en un botón en la barra superior |
| **Deshacer** | Presiona `Ctrl+Z` o haz clic en "↶ Undo" |
| **Rehacer** | Presiona `Ctrl+Shift+Z` o haz clic en "↷ Redo" |
| **Nueva hoja** | Haz clic en "🗑️ CLEAR" |
| **Guardar** | Haz clic en "💾 SAVE" |

## 3. Herramientas Disponibles

- **✏️ Pincel (Brush)**: Dibuja con trazo continuo
- **🧹 Goma (Eraser)**: Borra con trazo blanco
- **🪣 Cubeta (Bucket)**: Rellena áreas conexas
- **🧿 Selector de Color (Picker)**: Muestrea un color

## 4. Paleta de Colores

**10 colores vibrantes** en el panel izquierdo:
- Rojo, Naranja, Amarillo, Verde, Cian
- Azul, Púrpura, Rosa, Negro, Blanco

Haz clic en un color para seleccionarlo (borde blanco indicador)

## 5. Guardar Dibujos

Los dibujos se guardan en:
```
outputs/ilumina_TIMESTAMP.png
```

**Ejemplo**: `outputs/ilumina_1732632000.png`

## 6. Compilar Release (Optimizado)

```bash
cargo build --release
./target/release/ilumina
```

**Tiempo**: ~4 minutos (primera vez)
**Tamaño**: 12 MB

## 7. Ejecutar Pruebas

```bash
cargo test
# Resultado: 21/21 tests ✅
```

---

## 📋 Especificaciones Técnicas

| Aspecto | Valor |
|--------|-------|
| Ventana | 1024×768 |
| Canvas | 800×600 (RGBA) |
| Lenguaje | Rust 2021 |
| Framework UI | eframe/egui |
| Compilación | 0 warnings, 0 errors |
| Tests | 21/21 passed |

---

## 🆘 Troubleshooting

### "Command 'cargo' not found"
Instala Rust:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### "Failed to create window"
Verifica que tienes X11 o Wayland disponibles:
```bash
echo $DISPLAY  # Debe mostrar algo como :0 o :1
```

### "Compilation error"
Asegúrate de estar en la carpeta correcta:
```bash
cd /home/rodrigo/ilumina
cargo clean
cargo build
```

---

## 💡 Consejos de Uso

1. **Para niños pequeños**: Los botones están diseñados para dedos pequeños (60-70 px)
2. **Deshacer es rápido**: Presiona `Ctrl+Z` varias veces para volver atrás
3. **Relleno suave**: La "Cubeta" tiene tolerancia RGB ±30 para bordes suaves
4. **Sin frustración**: Puedes deshacer cualquier acción al instante

---

## 📚 Documentación Completa

Para más detalles, consulta:
- [README.md](README.md) - Descripción general
- [LAUNCH.md](LAUNCH.md) - Inicio rápido (2 minutos)
- [ARCHITECTURE.md](ARCHITECTURE.md) - Detalles técnicos
- [agents.md](agents.md) - Plan de desarrollo

---

**¡Listo para dibujar! 🎨**
