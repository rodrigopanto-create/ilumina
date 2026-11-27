//! Canvas management for drawing.
//!
//! Handles the RGBA buffer, pixel drawing, and basic color operations.

#![allow(dead_code)]

use crate::palette::PaletteColor;

/// The drawing canvas with RGBA color buffer.
pub struct Canvas {
    buffer: Vec<u8>,  // RGBA bytes: [r, g, b, a, r, g, b, a, ...]
    width: usize,
    height: usize,
    brush_radius: usize,
}

impl Canvas {
    /// Create a new canvas with given dimensions, filled with white.
    pub fn new(width: usize, height: usize) -> Self {
        let mut buffer = vec![0u8; width * height * 4];
        // Fill with white (255, 255, 255, 255)
        for chunk in buffer.chunks_exact_mut(4) {
            chunk[0] = 255; // R
            chunk[1] = 255; // G
            chunk[2] = 255; // B
            chunk[3] = 255; // A
        }

        Self {
            buffer,
            width,
            height,
            brush_radius: 8,
        }
    }

    /// Get dimensions.
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Get the raw RGBA buffer.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// Get mutable reference to the buffer.
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        &mut self.buffer
    }

    /// Get pixel at (x, y) as RGBA.
    pub fn get_pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y * self.width + x) * 4;
        Some([
            self.buffer[index],
            self.buffer[index + 1],
            self.buffer[index + 2],
            self.buffer[index + 3],
        ])
    }

    /// Set pixel at (x, y) to a color.
    pub fn set_pixel(&mut self, x: i32, y: i32, color: PaletteColor) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let x = x as usize;
        let y = y as usize;
        let index = (y * self.width + x) * 4;
        let rgba = color.to_rgba();
        self.buffer[index] = rgba[0];
        self.buffer[index + 1] = rgba[1];
        self.buffer[index + 2] = rgba[2];
        self.buffer[index + 3] = rgba[3];
    }

    /// Draw a filled circle (brush stroke) at (cx, cy).
    pub fn draw_circle(&mut self, cx: i32, cy: i32, color: PaletteColor) {
        let radius = self.brush_radius as i32;
        let r_squared = radius * radius;

        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= r_squared {
                    self.set_pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    /// Draw a line from (x0, y0) to (x1, y1) using Bresenham-like interpolation.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: PaletteColor) {
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let steps = if dx > dy { dx } else { dy };

        if steps == 0 {
            self.draw_circle(x0, y0, color);
            return;
        }

        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = x0 as f32 + (x1 as f32 - x0 as f32) * t;
            let y = y0 as f32 + (y1 as f32 - y0 as f32) * t;
            self.draw_circle(x.round() as i32, y.round() as i32, color);
        }
    }

    /// Set brush radius.
    pub fn set_brush_radius(&mut self, radius: usize) {
        self.brush_radius = radius.max(1);
    }

    /// Get current brush radius.
    pub fn brush_radius(&self) -> usize {
        self.brush_radius
    }

    /// Clear canvas to white.
    pub fn clear(&mut self) {
        for chunk in self.buffer.chunks_exact_mut(4) {
            chunk[0] = 255;
            chunk[1] = 255;
            chunk[2] = 255;
            chunk[3] = 255;
        }
    }

    /// Load an image as the canvas background.
    /// The image buffer must be exactly width×height×4 bytes (RGBA).
    pub fn load_image(&mut self, image_buffer: Vec<u8>) {
        if image_buffer.len() == self.buffer.len() {
            self.buffer = image_buffer;
        }
    }

    /// Create a snapshot of the current buffer for history.
    pub fn snapshot(&self) -> Vec<u8> {
        self.buffer.clone()
    }

    /// Restore from a snapshot.
    pub fn restore(&mut self, buffer: Vec<u8>) {
        if buffer.len() == self.buffer.len() {
            self.buffer = buffer;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(100, 100);
        let (w, h) = canvas.dimensions();
        assert_eq!(w, 100);
        assert_eq!(h, 100);
        assert_eq!(canvas.buffer().len(), 100 * 100 * 4);
    }

    #[test]
    fn test_set_get_pixel() {
        let mut canvas = Canvas::new(10, 10);
        let color = PaletteColor::new(255, 0, 0);
        canvas.set_pixel(5, 5, color);

        let pixel = canvas.get_pixel(5, 5);
        assert!(pixel.is_some());
        let [r, g, b, a] = pixel.unwrap();
        assert_eq!(r, 255);
        assert_eq!(g, 0);
        assert_eq!(b, 0);
        assert_eq!(a, 255);
    }

    #[test]
    fn test_out_of_bounds() {
        let mut canvas = Canvas::new(10, 10);
        let color = PaletteColor::new(255, 0, 0);
        canvas.set_pixel(100, 100, color);

        let pixel = canvas.get_pixel(100, 100);
        assert!(pixel.is_none());
    }

    #[test]
    fn test_clear() {
        let mut canvas = Canvas::new(10, 10);
        let color = PaletteColor::new(255, 0, 0);
        canvas.set_pixel(5, 5, color);
        canvas.clear();

        let pixel = canvas.get_pixel(5, 5);
        assert_eq!(pixel, Some([255, 255, 255, 255]));
    }

    #[test]
    fn test_brush_radius() {
        let mut canvas = Canvas::new(100, 100);
        canvas.set_brush_radius(5);
        assert_eq!(canvas.brush_radius(), 5);
    }
}
