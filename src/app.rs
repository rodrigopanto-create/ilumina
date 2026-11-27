//! Main application state and UI for Ilumina.

use crate::{
    canvas::Canvas,
    history::{HistoryEntry, UndoStack},
    palette::{Palette, PaletteColor},
    tools::Tool,
};
use egui::{ColorImage, TextureHandle};

/// Main application state.
pub struct IluminaApp {
    canvas: Canvas,
    history: UndoStack,
    palette: Vec<PaletteColor>,
    current_color: usize,  // Index into palette
    current_tool: Tool,
    texture: Option<TextureHandle>,
    #[allow(dead_code)]
    last_draw_pos: Option<(i32, i32)>,
    show_save_feedback: bool,
    save_feedback_time: f32,
    outputs_dir_created: bool,
}

impl IluminaApp {
    pub fn new() -> Self {
        let canvas = Canvas::new(800, 600);

        // Push initial state to history
        let mut history = UndoStack::new(50);
        history.push(HistoryEntry::new(
            canvas.snapshot(),
            800,
            600,
        ));

        Self {
            canvas,
            history,
            palette: Palette::COLORS.to_vec(),
            current_color: 2,  // Blue
            current_tool: Tool::Brush,
            texture: None,
            last_draw_pos: None,
            show_save_feedback: false,
            save_feedback_time: 0.0,
            outputs_dir_created: false,
        }
    }

    #[allow(dead_code)]
    fn get_current_color(&self) -> PaletteColor {
        self.palette[self.current_color % self.palette.len()]
    }

    fn update_texture(&mut self, ctx: &egui::Context) {
        let (w, h) = self.canvas.dimensions();
        let buffer = self.canvas.buffer();
        let color_image = ColorImage::from_rgba_unmultiplied([w, h], buffer);
        self.texture = Some(ctx.load_texture("canvas", color_image, Default::default()));
    }

    fn draw_ui(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Tools panel (left)
                    ui.vertical(|ui| {
                        ui.label("🛠️");
                        for tool in Tool::ALL {
                            let response = ui.selectable_value(
                                &mut self.current_tool,
                                *tool,
                                tool.emoji(),
                            );
                            if response.clicked() {
                                // Tool changed feedback
                            }
                        }
                        ui.separator();
                        if ui.button("↶ Undo").clicked() && self.history.can_undo() {
                            if let Some(entry) = self.history.undo() {
                                self.canvas.restore(entry.buffer().to_vec());
                            }
                        }
                        if ui.button("🗑️ Clear").clicked() {
                            self.canvas.clear();
                            self.history.push(HistoryEntry::new(
                                self.canvas.snapshot(),
                                800,
                                600,
                            ));
                        }
                        if ui.button("💾 Save").clicked() {
                            self.save_drawing();
                        }
                    });

                    ui.separator();

                    // Canvas area (center)
                    ui.vertical(|ui| {
                        ui.label("🎨 Canvas");
                        if let Some(texture) = &self.texture {
                            ui.image(texture);
                        } else {
                            ui.label("Loading canvas...");
                        }
                    });

                    ui.separator();

                    // Color palette (right)
                    ui.vertical(|ui| {
                        ui.label("🎨");
                        for (i, _color) in self.palette.iter().enumerate() {
                            let response = ui.selectable_value(
                                &mut self.current_color,
                                i,
                                format!("{}", i),
                            );
                            if response.clicked() {
                                // Color selected feedback
                            }
                        }
                    });
                });
            });
    }

    fn save_drawing(&mut self) {
        // Create outputs directory if it doesn't exist
        if !self.outputs_dir_created {
            let _ = std::fs::create_dir_all("outputs");
            self.outputs_dir_created = true;
        }

        // Generate filename with timestamp
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let filename = format!("outputs/ilumina_{}.png", timestamp);
        let (w, h) = self.canvas.dimensions();

        if let Err(e) = image::save_buffer(
            &filename,
            self.canvas.buffer(),
            w as u32,
            h as u32,
            image::ColorType::Rgba8,
        ) {
            eprintln!("Failed to save drawing: {}", e);
        } else {
            self.show_save_feedback = true;
            self.save_feedback_time = 1.0;
        }
    }
}

impl Default for IluminaApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for IluminaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update texture if needed
        if self.texture.is_none() {
            self.update_texture(ctx);
        }

        // Handle save feedback timer
        if self.show_save_feedback {
            self.save_feedback_time -= ctx.input(|i| i.unstable_dt).min(0.016); // ~60 FPS
            if self.save_feedback_time <= 0.0 {
                self.show_save_feedback = false;
            }
        }

        // Draw UI
        self.draw_ui(ctx);

        // Show save feedback
        if self.show_save_feedback {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.colored_label(egui::Color32::GREEN, "✓ Drawing saved!");
            });
        }

        // Handle keyboard input for undo
        if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.ctrl) {
            if let Some(entry) = self.history.undo() {
                self.canvas.restore(entry.buffer().to_vec());
                self.update_texture(ctx);
            }
        }

        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}

