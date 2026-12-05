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

// Web initialization
#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(start)]
    pub fn main() {
        console_error_panic_hook::set_once();
        
        let web_options = eframe::WebOptions::default();
        wasm_bindgen_futures::spawn_local(async move {
            let start_result = eframe::WebRunner::new()
                .start(
                    "#app",
                    web_options,
                    Box::new(|_cc| Box::new(crate::IluminaApp::new())),
                )
                .await;

            if let Err(e) = start_result {
                web_sys::console::error_1(&format!("Failed to start eframe: {:?}", e).into());
            }
        });
    }
}

