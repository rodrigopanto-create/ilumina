# 🎨 Ilumina - Drawing App for Children (Windows)

A simple, beautiful drawing application designed for 5-year-old children. Maximum simplicity and immediate visual feedback.

## 📦 What's Inside

- `ilumina.exe` - Main executable (Windows)
- `run.bat` - Easy launcher script
- `imgs/` - Preloaded coloring pages (6 images)
- `outputs/` - Directory for saving artwork

## 🚀 How to Run

### Option 1: Using the launcher (Easiest)
```
Double-click: run.bat
```

### Option 2: Direct execution
```
Double-click: ilumina.exe
```

Or from Command Prompt:
```cmd
ilumina.exe
```

## 🎨 Features

✅ **16 vibrant colors** - Easy to select and scroll
✅ **Large buttons** - Perfect for small hands
✅ **Drawing tools** - Brush, Eraser, Bucket Fill, Color Picker
✅ **Undo/Redo** - Instant mistake correction
✅ **Coloring pages** - Load images to color (1408x768)
✅ **Sound effects** - Instant feedback
✅ **Save artwork** - PNG export to `outputs/` folder
✅ **Custom cursor** - Visual feedback for brush position

## 🎯 Controls

| Button | Action |
|--------|--------|
| **C** (left panel) | Select colors (scroll to see all) |
| **TOOLS** | 1=Brush, 2=Eraser, 3=Bucket, 4=Picker |
| **HISTORY** | ⟲ Undo, ⤴ Redo |
| **SAVE** | Export drawing as PNG |
| **LOAD** | Import image (JPG/PNG 1408x768) |
| **IMAGES** | ◀ Previous, ▶ Next (carousel) |

## 📐 Image Requirements

For best results, images should be:
- **Resolution:** 1408x768 pixels
- **Format:** JPG or PNG
- **Size:** 600-1000 KB recommended
- **Content:** Line art / coloring pages work best

## 💾 Saving Artwork

Drawings are automatically saved to the `outputs/` folder with timestamps:
- Format: PNG (high quality)
- Filename: `ilumina_YYYYMMDD_HHMMSS.png`
- Access from: `.\outputs\` subfolder

## 🔧 Technical Details

- **Built with:** Rust + egui (immediate mode GUI)
- **Platform:** Windows (x86_64)
- **Dependencies:** Bundled (no installation needed)
- **File size:** ~7.4 MB executable

## ⚙️ System Requirements

- **OS:** Windows 7 or later (x86_64)
- **RAM:** 512MB minimum
- **Display:** 1024x768 or higher
- **Sound:** Optional (speakers recommended for feedback)

## 🐛 Troubleshooting

**App doesn't start:**
- Make sure you're running on Windows x86_64 (64-bit)
- Try running `ilumina.exe` directly instead of `run.bat`
- Check that all files are in the same folder

**Images not loading:**
- Check image dimensions (should be 1408x768)
- Ensure files are JPG or PNG format
- Place images in `imgs/` folder in the same directory

**No sound:**
- Check system volume
- Some sounds may require audio driver setup

**Missing Visual C++ Runtime:**
- If you see "VCRUNTIME140.dll not found" error, install:
  - Microsoft Visual C++ Redistributable for Visual Studio 2015-2022
  - Download from: https://support.microsoft.com/en-us/help/2977003

## 📝 Version

Ilumina v0.1.0 (Windows) - Phase 10
Release Date: 2026-11-28

## 👨‍👩‍👧 For Parents

This app is designed to be:
- **Safe** - No internet connection, offline only
- **Simple** - Minimal text, big buttons
- **Responsive** - Instant visual feedback
- **Tolerant** - Easy undo for mistakes

Perfect for creative play and learning!

---

Made with ❤️ for children's creativity
