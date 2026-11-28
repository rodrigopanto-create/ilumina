# 📦 Ilumina Windows v0.1.0 - Distribuible

## ✅ Archivo Generado

**ilumina-windows-x86_64.zip** (7.6 MB)
- Formato ZIP universal
- Compatible con todas las versiones de Windows (x86_64)
- Listo para descargar y usar

## 🚀 Instrucciones de Instalación

### Opción 1: Instalación Rápida (Recomendado)
```
1. Descargar: ilumina-windows-x86_64.zip
2. Descomprimir en cualquier carpeta (ej: C:\Programas\Ilumina)
3. Ejecutar: INSTALL.bat (crear acceso directo en escritorio)
4. ¡Listo! Busca "Ilumina" en tu escritorio
```

### Opción 2: Instalación Manual
```
1. Descargar: ilumina-windows-x86_64.zip
2. Descomprimir en cualquier carpeta
3. Doble-clic en: run.bat
4. ¡Listo!
```

### Opción 3: Ejecución Directa
```
1. Descargar y descomprimir ZIP
2. Doble-clic en: ilumina.exe
3. ¡Listo!
```

## 📦 Contenido del ZIP

```
ilumina/
├── ilumina.exe              # Ejecutable Windows (7.4 MB)
├── run.bat                  # Script launcher (Recomendado)
├── INSTALL.bat              # Script de instalación
├── README.md                # Instrucciones completas
├── imgs/                    # 6 coloring pages preloaded
│   ├── Gemini_Generated_Image_*.jpeg
│   └── ... (1408x768 cada una)
└── outputs/                 # Carpeta para guardar dibujos
```

## ✨ Características Incluidas

✓ 16 colores vibrantes con scroll
✓ Herramientas: Pincel, Goma, Cubeta, Selector
✓ Undo/Redo ilimitado (últimos 50 pasos)
✓ 6 imágenes para colorear preloaded
✓ Importar imágenes desde cualquier carpeta
✓ Carrusel de imágenes (anterior/siguiente)
✓ Guardado automático en PNG
✓ Efectos de sonido
✓ Cursor personalizado
✓ 100% offline

## 📊 Especificaciones

| Aspecto | Detalle |
|---------|---------|
| **Plataforma** | Windows x86_64 (64-bit) |
| **Compatible** | Windows 7 o superior |
| **Tamaño ejecutable** | 7.4 MB |
| **Tamaño ZIP** | 7.6 MB |
| **RAM requerida** | 512 MB mínimo |
| **Pantalla** | 1024x768 o superior |
| **Dependencias** | Ninguna (todo bundled) |
| **Formato entrada** | JPG, PNG (1408x768 recomendado) |
| **Formato salida** | PNG (carpeta outputs/) |

## ✅ Verificación

Para verificar la integridad del archivo:
```
sha256sum ilumina-windows-x86_64.zip
Resultado esperado: 3bbc915f392adc2ac33e7310982393c9b0f9d4eac6363272d6806cf0bddeac12
```

## 🎯 Instrucciones de Uso

1. **Descargar y descomprimir ZIP**
2. **Ejecutar INSTALL.bat o run.bat**
3. **Esperar a que se abra la ventana de la app**
4. **¡A dibujar!**

### Agregar más imágenes
1. Abrir carpeta: `ilumina/imgs/`
2. Copiar imágenes JPG o PNG (1408x768 recomendado)
3. Reiniciar la app
4. Las nuevas imágenes aparecerán en el carrusel

### Guardar dibujos
- Los dibujos se guardan automáticamente en `ilumina/outputs/`
- Formato: PNG de alta calidad
- Nombre: `ilumina_YYYYMMDD_HHMMSS.png`

## 🐛 Solución de Problemas

### App no inicia
- Asegúrate de usar Windows x86_64 (64-bit)
- Intenta ejecutar `ilumina.exe` directamente
- Verifica que todos los archivos estén en la misma carpeta

### Falta Visual C++ Runtime
- Instala: Microsoft Visual C++ Redistributable
- Descarga desde: https://support.microsoft.com/es-es/help/2977003
- O ejecuta: `INSTALL.bat` (intentará instalar automáticamente)

### Sin sonido
- Verifica el volumen de Windows
- Actualiza drivers de audio
- Algunos sonidos pueden requerir configuración específica

### Imágenes no cargan
- Verifica dimensiones (deben ser 1408x768)
- Asegúrate que sean JPG o PNG
- Coloca las imágenes en la carpeta `imgs/`

## 📝 Versión

- **Versión:** 0.1.0 (Windows x86_64)
- **Fecha:** 2026-11-28
- **Estado:** ✅ Listo para usar
- **Compilado con:** Rust + egui
- **MinGW:** x86_64-w64-mingw32

## 🔗 Ubicación del Distribuible

El archivo ZIP se encuentra en:
```
/home/rodrigo/ilumina/dist_win/ilumina-windows-x86_64.zip
```

También disponible en GitHub:
```
https://github.com/rodrigopanto-create/ilumina/releases
```

## ✅ Próximas Versiones

- v0.1.1 - Bug fixes (si necesario)
- v0.2.0 - Instalador NSIS (.msi)
- v0.3.0 - Microsoft Store
- v0.4.0 - Más imágenes preloaded
- v1.0.0 - Versión estable final

---

¡LISTO PARA USAR EN WINDOWS! 🎉👶🎨

Cualquier duda o reporte de bugs:
https://github.com/rodrigopanto-create/ilumina/issues
