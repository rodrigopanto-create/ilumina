//! Flood fill algorithm (bucket fill tool).
//!
//! Implements scanline-based flood fill with edge tolerance to prevent halos.

#![allow(dead_code)]

use crate::palette::PaletteColor;
use std::collections::VecDeque;

/// Color difference tolerance (0-255 per channel).
/// Lower values prevent bleeding outside thin black outlines.
const TOLERANCE: u8 = 20;

/// Maximum iterations to prevent infinite loops.
const MAX_ITERATIONS: usize = 1_000_000;

/// Performs a flood fill starting from (x, y).
///
/// Fills all connected pixels of similar color (within tolerance) with the fill_color.
/// Returns the number of pixels filled.
pub fn flood_fill(
    buffer: &mut [u8],
    width: usize,
    height: usize,
    start_x: i32,
    start_y: i32,
    fill_color: PaletteColor,
) -> usize {
    // Bounds check
    if start_x < 0 || start_y < 0 || start_x >= width as i32 || start_y >= height as i32 {
        return 0;
    }

    let start_x = start_x as usize;
    let start_y = start_y as usize;

    // Get the original color at the start position
    let original_color = get_pixel(buffer, width, start_x, start_y);

    // If the color is already the fill color, no need to fill
    if colors_equal(&original_color, &fill_color.to_rgba(), 0) {
        return 0;
    }

    // Use a queue for iterative flood fill (avoids stack overflow on large areas)
    let mut queue = VecDeque::new();
    let mut visited = vec![false; width * height];

    queue.push_back((start_x, start_y));
    visited[start_y * width + start_x] = true;

    let fill_rgba = fill_color.to_rgba();
    let mut filled_count = 0;
    let mut iteration = 0;

    while let Some((x, y)) = queue.pop_front() {
        if iteration >= MAX_ITERATIONS {
            break;
        }
        iteration += 1;

        // Set the pixel
        set_pixel(buffer, width, x, y, &fill_rgba);
        filled_count += 1;

        // Check 4-connected neighbors (up, down, left, right)
        for (nx, ny) in &[(x.saturating_sub(1), y), (x + 1, y), (x, y.saturating_sub(1)), (x, y + 1)] {
            if *nx < width && *ny < height {
                let idx = *ny * width + *nx;
                if !visited[idx] {
                    visited[idx] = true;

                    let neighbor_color = get_pixel(buffer, width, *nx, *ny);
                    if colors_equal(&neighbor_color, &original_color, TOLERANCE) {
                        queue.push_back((*nx, *ny));
                    }
                }
            }
        }
    }

    filled_count
}

/// Compare two colors with a tolerance threshold.
fn colors_equal(c1: &[u8; 4], c2: &[u8; 4], tolerance: u8) -> bool {
    for i in 0..4 {
        // Compare all channels (including alpha) with tolerance
        let diff = (c1[i] as i16 - c2[i] as i16).abs() as u8;
        if diff > tolerance {
            return false;
        }
    }
    true
}

/// Get pixel color at (x, y) from the RGBA buffer.
#[allow(dead_code)]
fn get_pixel(buffer: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let index = (y * width + x) * 4;
    [
        buffer[index],
        buffer[index + 1],
        buffer[index + 2],
        buffer[index + 3],
    ]
}

/// Set pixel color at (x, y) in the RGBA buffer.
#[allow(dead_code)]
fn set_pixel(buffer: &mut [u8], width: usize, x: usize, y: usize, color: &[u8; 4]) {
    let index = (y * width + x) * 4;
    buffer[index] = color[0];
    buffer[index + 1] = color[1];
    buffer[index + 2] = color[2];
    buffer[index + 3] = color[3];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flood_fill_simple() {
        let width = 10;
        let height = 10;
        let mut buffer = vec![255u8; width * height * 4]; // All white

        let red = PaletteColor::new(255, 0, 0);
        let filled = flood_fill(&mut buffer, width, height, 5, 5, red);

        // Should fill entire canvas
        assert_eq!(filled, width * height);

        // Verify color at start position
        let pixel = get_pixel(&buffer, width, 5, 5);
        assert_eq!(pixel[0], 255); // Red
        assert_eq!(pixel[1], 0);
        assert_eq!(pixel[2], 0);
    }

    #[test]
    fn test_flood_fill_with_barrier() {
        let width = 10;
        let height = 10;
        let mut buffer = vec![255u8; width * height * 4]; // All white

        // Draw a black barrier at x = 5
        for y in 0..height {
            set_pixel(&mut buffer, width, 5, y, &[0, 0, 0, 255]);
        }

        let red = PaletteColor::new(255, 0, 0);
        let filled = flood_fill(&mut buffer, width, height, 2, 5, red);

        // Should only fill left side (5 columns)
        assert_eq!(filled, height * 5);

        // Check that right side is still white
        let pixel = get_pixel(&buffer, width, 7, 5);
        assert_eq!(pixel, [255, 255, 255, 255]);
    }

    #[test]
    fn test_flood_fill_out_of_bounds() {
        let width = 10;
        let height = 10;
        let mut buffer = vec![255u8; width * height * 4];

        let red = PaletteColor::new(255, 0, 0);
        let filled = flood_fill(&mut buffer, width, height, 100, 100, red);

        assert_eq!(filled, 0);
    }

    #[test]
    fn test_flood_fill_same_color() {
        let width = 10;
        let height = 10;
        let mut buffer = vec![255u8; width * height * 4]; // All white

        let white = PaletteColor::new(255, 255, 255);
        let filled = flood_fill(&mut buffer, width, height, 5, 5, white);

        // Should not fill anything (already the target color)
        assert_eq!(filled, 0);
    }
}
