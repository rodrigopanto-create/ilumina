//! Image loader module for importing images to color/paint on.
//! 
//! Supports loading JPEG and PNG images, scaling them to canvas dimensions (800x600),
//! and converting to RGBA format for display on the drawing canvas.

use image::io::Reader as ImageReader;
use std::path::Path;

/// Result type for image operations
pub type ImageResult<T> = Result<T, ImageError>;

/// Errors that can occur during image loading
#[derive(Debug, Clone)]
pub enum ImageError {
    InvalidPath,
    FileNotFound,
    InvalidFormat,
    ScalingFailed,
    ConversionFailed,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageError::InvalidPath => write!(f, "Invalid file path"),
            ImageError::FileNotFound => write!(f, "File not found"),
            ImageError::InvalidFormat => write!(f, "Invalid image format (must be JPEG or PNG)"),
            ImageError::ScalingFailed => write!(f, "Failed to scale image"),
            ImageError::ConversionFailed => write!(f, "Failed to convert image to RGBA"),
        }
    }
}

impl std::error::Error for ImageError {}

/// Load an image from disk and scale it to 800x600 RGBA format
/// 
/// # Arguments
/// * `path` - Path to the image file (JPG or PNG)
/// 
/// # Returns
/// * `ImageResult<Vec<u8>>` - RGBA8888 buffer (800×600×4 = 1920000 bytes)
pub fn load_and_scale_to_canvas(path: &str) -> ImageResult<Vec<u8>> {
    // Validate path
    let path = Path::new(path);
    if !path.exists() {
        return Err(ImageError::FileNotFound);
    }

    // Load image
    let reader = ImageReader::open(path)
        .map_err(|_| ImageError::InvalidFormat)?;
    
    let image = reader.decode()
        .map_err(|_| ImageError::ConversionFailed)?;

    // Scale to canvas size (800x600)
    const CANVAS_WIDTH: u32 = 800;
    const CANVAS_HEIGHT: u32 = 600;
    
    let scaled = image.resize_exact(
        CANVAS_WIDTH,
        CANVAS_HEIGHT,
        image::imageops::FilterType::CatmullRom,
    );

    // Convert to RGBA8
    let rgba = scaled.to_rgba8();
    
    // Convert to Vec<u8> in RGBA format, ensuring all pixels have full opacity (alpha=255)
    let raw = rgba.into_raw();
    
    // Ensure all alpha values are 255 (fully opaque)
    let mut result = raw.clone();
    for i in (3..result.len()).step_by(4) {
        result[i] = 255; // Set alpha to fully opaque
    }
    
    Ok(result)
}

/// List available images in a directory
/// 
/// # Arguments
/// * `dir_path` - Directory path to search
/// 
/// # Returns
/// * `ImageResult<Vec<String>>` - List of image file paths (JPG and PNG only)
pub fn list_images_in_dir(dir_path: &str) -> ImageResult<Vec<String>> {
    let dir = std::fs::read_dir(dir_path)
        .map_err(|_| ImageError::InvalidPath)?;
    
    let mut images = Vec::new();
    
    for entry in dir {
        if let Ok(entry) = entry {
            let path = entry.path();
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                if ext_str == "jpg" || ext_str == "jpeg" || ext_str == "png" {
                    if let Some(path_str) = path.to_str() {
                        images.push(path_str.to_string());
                    }
                }
            }
        }
    }
    
    images.sort();
    Ok(images)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_error_display() {
        let err = ImageError::FileNotFound;
        assert_eq!(err.to_string(), "File not found");
    }

    #[test]
    fn test_image_error_debug() {
        let err = ImageError::InvalidFormat;
        println!("{:?}", err);
    }
}
