//! Color palette for Ilumina.
//!
//! Provides a fixed set of vibrant, high-contrast colors suitable for children.

#![allow(dead_code)]

use egui::Color32;

/// A single color in the palette with RGB components.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaletteColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl PaletteColor {
    /// Create a new color from RGB components.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Convert to egui Color32 (RGBA with full opacity).
    pub fn to_color32(self) -> Color32 {
        Color32::from_rgb(self.r, self.g, self.b)
    }

    /// Convert to RGBA bytes format (used in ColorImage buffer).
    pub fn to_rgba(self) -> [u8; 4] {
        [self.r, self.g, self.b, 255]
    }

    /// Approximate luminance (for contrast detection).
    pub fn luminance(self) -> f32 {
        (self.r as f32 * 0.299 + self.g as f32 * 0.587 + self.b as f32 * 0.114) / 255.0
    }
}

/// Compact palette with 16 vibrant, high-contrast colors for children.
pub struct Palette;

impl Palette {
    /// All colors in the palette.
    pub const COLORS: &'static [PaletteColor] = &[
        // Primary bright colors (clean, no duplicates)
        PaletteColor::new(0xFF, 0x00, 0x00),  // Red
        PaletteColor::new(0xFF, 0xFF, 0x00),  // Yellow
        PaletteColor::new(0x00, 0x66, 0xFF),  // Blue
        PaletteColor::new(0x00, 0xCC, 0x00),  // Green
        PaletteColor::new(0xFF, 0x66, 0xFF),  // Pink
        PaletteColor::new(0xFF, 0x99, 0x00),  // Orange
        PaletteColor::new(0x00, 0xFF, 0xFF),  // Cyan
        PaletteColor::new(0x99, 0x33, 0xFF),  // Purple
        PaletteColor::new(0xFF, 0x33, 0x33),  // Light Red
        PaletteColor::new(0xFF, 0xCC, 0x66),  // Light Orange
        PaletteColor::new(0x66, 0xFF, 0x66),  // Light Green
        PaletteColor::new(0x66, 0x99, 0xFF),  // Light Blue
        PaletteColor::new(0xFF, 0x99, 0xFF),  // Light Pink
        PaletteColor::new(0x00, 0x00, 0x00),  // Black
        PaletteColor::new(0xFF, 0xFF, 0xFF),  // White
        PaletteColor::new(0x99, 0x99, 0x99),  // Gray
    ];

    /// Get a color by index (loops around if out of range).
    pub fn get(index: usize) -> PaletteColor {
        Self::COLORS[index % Self::COLORS.len()]
    }

    /// Get the default starting color (Blue).
    pub fn default_color() -> PaletteColor {
        Self::COLORS[2]  // Blue
    }

    /// Number of colors in the palette.
    pub const COUNT: usize = 16;

    /// White color constant.
    pub const WHITE: PaletteColor = PaletteColor::new(0xFF, 0xFF, 0xFF);

    /// Black color constant.
    pub const BLACK: PaletteColor = PaletteColor::new(0x00, 0x00, 0x00);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_creation() {
        let color = PaletteColor::new(255, 0, 0);
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 0);
        assert_eq!(color.b, 0);
    }

    #[test]
    fn test_palette_access() {
        let color = Palette::get(0);
        assert_eq!(color, Palette::COLORS[0]);
    }

    #[test]
    fn test_palette_wrap_around() {
        let color = Palette::get(100);
        assert_eq!(color, Palette::COLORS[100 % Palette::COUNT]);
    }

    #[test]
    fn test_color_to_rgba() {
        let color = PaletteColor::new(255, 128, 64);
        let rgba = color.to_rgba();
        assert_eq!(rgba, [255, 128, 64, 255]);
    }

    #[test]
    fn test_luminance() {
        let white = PaletteColor::new(255, 255, 255);
        let black = PaletteColor::new(0, 0, 0);
        assert!(white.luminance() > black.luminance());
    }
}
