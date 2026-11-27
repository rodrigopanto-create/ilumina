mod app;
mod audio;
mod canvas;
mod history;
mod image_loader;
mod palette;
mod tools;
mod flood_fill;

use app::IluminaApp;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 768.0]),
        ..Default::default()
    };

    eframe::run_native(
        "🎨 Ilumina",
        options,
        Box::new(|_cc| {
            Box::new(IluminaApp::new())
        }),
    )
}


