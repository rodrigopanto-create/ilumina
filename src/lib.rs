//! Ilumina: Drawing app for children 5+ years old.
//!
//! This library provides the core functionality for a simple, child-friendly
//! drawing application with immediate feedback, large buttons, and no complex menus.

pub mod app;
pub mod audio;
pub mod canvas;
pub mod history;
pub mod image_loader;
pub mod palette;
pub mod tools;
pub mod flood_fill;

pub use app::IluminaApp;
pub use audio::{AudioManager, SoundEffect};
pub use canvas::Canvas;
pub use history::UndoStack;
pub use image_loader::{load_and_scale_to_canvas, list_images_in_dir};
pub use palette::{Palette, PaletteColor};
pub use tools::Tool;
