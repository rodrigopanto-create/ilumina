//! Image loader module for importing images to color/paint on.
//! 
//! Supports loading JPEG and PNG images, scaling them to canvas dimensions (800x600),
//! and converting to RGBA format for display on the drawing canvas.

use image::io::Reader as ImageReader;
use std::path::Path;

/// Result type for image operations
pub type ImageResult<T> = Result<T, ImageError>;

pub const THUMBNAIL_SIZE: [usize; 2] = [96, 54];

/// Errors that can occur during image loading
#[derive(Debug, Clone)]
pub enum ImageError {
    InvalidPath,
    FileNotFound,
    InvalidFormat,
    ConversionFailed,
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageError::InvalidPath => write!(f, "Invalid file path"),
            ImageError::FileNotFound => write!(f, "File not found"),
            ImageError::InvalidFormat => write!(f, "Invalid image format (must be JPEG or PNG)"),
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

    scale_to_canvas(image)
}

/// Load an image from memory and scale it to the drawing canvas.
pub fn load_and_scale_bytes_to_canvas(bytes: &[u8]) -> ImageResult<Vec<u8>> {
    let image = image::load_from_memory(bytes)
        .map_err(|_| ImageError::ConversionFailed)?;

    scale_to_canvas(image)
}

/// Create a fixed-size RGBA thumbnail while preserving the source aspect ratio.
pub fn create_thumbnail(bytes: &[u8]) -> ImageResult<Vec<u8>> {
    let image = image::load_from_memory(bytes)
        .map_err(|_| ImageError::ConversionFailed)?;
    let thumbnail = image.thumbnail(THUMBNAIL_SIZE[0] as u32, THUMBNAIL_SIZE[1] as u32);
    let x = (THUMBNAIL_SIZE[0] as u32 - thumbnail.width()) / 2;
    let y = (THUMBNAIL_SIZE[1] as u32 - thumbnail.height()) / 2;
    let mut output = image::RgbaImage::from_pixel(
        THUMBNAIL_SIZE[0] as u32,
        THUMBNAIL_SIZE[1] as u32,
        image::Rgba([255, 255, 255, 255]),
    );
    image::imageops::overlay(&mut output, &thumbnail.to_rgba8(), x.into(), y.into());
    Ok(output.into_raw())
}

fn scale_to_canvas(image: image::DynamicImage) -> ImageResult<Vec<u8>> {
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
    use std::io::Cursor;

    fn one_pixel_png() -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([12, 34, 56, 255]));
        let mut bytes = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    #[test]
    fn test_load_and_thumbnail_from_memory() {
        let bytes = one_pixel_png();

        assert_eq!(load_and_scale_bytes_to_canvas(&bytes).unwrap().len(), 800 * 600 * 4);
        assert_eq!(
            create_thumbnail(&bytes).unwrap().len(),
            THUMBNAIL_SIZE[0] * THUMBNAIL_SIZE[1] * 4
        );
    }

    #[test]
    fn test_thumbnail_preserves_aspect_ratio() {
        let image = image::RgbaImage::from_pixel(2, 1, image::Rgba([12, 34, 56, 255]));
        let mut bytes = Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();

        let thumbnail = create_thumbnail(&bytes.into_inner()).unwrap();
        let pixel = |x: usize, y: usize| {
            let offset = (y * THUMBNAIL_SIZE[0] + x) * 4;
            &thumbnail[offset..offset + 4]
        };

        assert_eq!(pixel(48, 0), &[255, 255, 255, 255]);
        assert_eq!(pixel(48, 3), &[12, 34, 56, 255]);
    }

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
