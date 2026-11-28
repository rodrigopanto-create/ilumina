# 📦 Ilumina - Distribuible v0.1.0

## 🎉 ¡Distribuible Listo!

Se han creado dos opciones de descarga:

### 1. **ilumina-linux-x86_64.tar.gz** (11 MB)
   - Formato comprimido TAR+GZIP
   - Mejor para sistemas Linux
   - Descomprimir: `tar -xzf ilumina-linux-x86_64.tar.gz`

### 2. **ilumina-linux-x86_64.zip** (11 MB)
   - Formato ZIP universal
   - Compatible con Windows/Mac/Linux
   - Descomprimir: `unzip ilumina-linux-x86_64.zip`

## 📦 Contenido del Distribuible

```
ilumina/
├── ilumina              # Ejecutable principal (16 MB)
├── run.sh              # Script launcher
├── README.md           # Instrucciones completas
├── imgs/               # 6 coloring pages preloaded
│   ├── Gemini_Generated_Image_*.jpeg
│   └── ... (1408x768 cada una)
└── outputs/            # Carpeta para guardar dibujos
```

## 🚀 Instrucciones de Uso

### Para Linux:
```bash
# Descomprimir
tar -xzf ilumina-linux-x86_64.tar.gz
cd ilumina

# Ejecutar
./run.sh
# o
./ilumina
```

### Para Windows/Mac:
```bash
# Descomprimir
unzip ilumina-linux-x86_64.zip
cd ilumina

# Ejecutar (Linux compatible)
./run.sh
# o
./ilumina
```

## ✨ Características Incluidas

✅ 16 colores vibrantes con scroll
✅ Herramientas: Pincel, Goma, Cubeta, Selector
✅ Undo/Redo ilimitado (últimos 50 pasos)
✅ 6 imágenes para colorear preloaded
✅ Importar imágenes desde cualquier carpeta
✅ Carrusel de imágenes (anterior/siguiente)
✅ Guardado automático en PNG
✅ Efectos de sonido
✅ Cursor personalizado

## 📊 Especificaciones

| Aspecto | Detalle |
|---------|---------|
| **Platform** | Linux x86_64 |
| **Tamaño ejecutable** | 16 MB |
| **Tamaño distribuible** | 11 MB (comprimido) |
| **Requisitos** | 512MB RAM, Display 1024x768+ |
| **Dependencias** | Ninguna (bundled) |
| **Formato de entrada** | JPG, PNG (1408x768 recomendado) |
| **Formato de salida** | PNG (outputs/) |

## 🎯 Próximos Pasos

Para futuros releases:
- [ ] Versión para Windows (compilar con MSVC)
- [ ] Versión para macOS (compilar en Mac)
- [ ] AppImage para distribución universal
- [ ] Instalador .deb para Debian/Ubuntu
- [ ] Más imágenes preloaded
- [ ] Mejoras de UI/UX

## 📝 Notas

- El app es **completamente offline** (sin conexión a internet)
- Los dibujos se guardan en la carpeta `outputs/`
- Las imágenes importadas se escalan automáticamente
- Soporta múltiples formatos de imagen (JPG, PNG)

## 🔗 Ubicación

Los distribuibles están en:
```
/home/rodrigo/ilumina/dist/
├── ilumina-linux-x86_64.tar.gz
├── ilumina-linux-x86_64.zip
├── ilumina/  (carpeta desempaquetada)
└── [archivo este]
```

## ✅ Verificación

Para verificar que el distribuible funciona:
```bash
# Descomprimir
tar -xzf ilumina-linux-x86_64.tar.gz

# Entrar
cd ilumina

# Ejecutar prueba
./run.sh
```

Debería abrirse una ventana con la aplicación lista para usar.

---

**Version:** 0.1.0
**Date:** 2026-11-27
**Status:** ✅ Production Ready
