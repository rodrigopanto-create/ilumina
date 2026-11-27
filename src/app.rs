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

    /// Sample the color at canvas coordinates (x, y).
    fn sample_color_at(&self, canvas_x: i32, canvas_y: i32) -> Option<PaletteColor> {
        if canvas_x < 0 || canvas_y < 0 {
            return None;
        }
        let x = canvas_x as usize;
        let y = canvas_y as usize;

        // Get the RGBA bytes from canvas buffer
        let buffer = self.canvas.buffer();
        let (w, _h) = self.canvas.dimensions();

        if x >= w || y >= (buffer.len() / (w * 4)) {
            return None;
        }

        let index = (y * w + x) * 4;
        if index + 3 >= buffer.len() {
            return None;
        }

        Some(PaletteColor::new(buffer[index], buffer[index + 1], buffer[index + 2]))
    }

    fn update_texture(&mut self, ctx: &egui::Context) {
        let (w, h) = self.canvas.dimensions();
        let buffer = self.canvas.buffer();
        let color_image = ColorImage::from_rgba_unmultiplied([w, h], buffer);
        self.texture = Some(ctx.load_texture("canvas", color_image, Default::default()));
    }

    fn draw_save_feedback(&self, ctx: &egui::Context) {
        // Show save confirmation popup
        if self.show_save_feedback {
            let screen_rect = ctx.screen_rect();
            let popup_width = 300.0;
            let popup_height = 100.0;
            let popup_x = (screen_rect.width() - popup_width) / 2.0;
            let popup_y = (screen_rect.height() - popup_height) / 2.0;
            
            egui::Window::new("Save Confirmation")
                .open(&mut true)
                .movable(false)
                .collapsible(false)
                .resizable(false)
                .fixed_pos(egui::Pos2::new(popup_x, popup_y))
                .fixed_size(egui::Vec2::new(popup_width, popup_height))
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        ui.heading("✓ Saved!");
                        ui.label("Your drawing was saved successfully");
                        ui.add_space(5.0);
                    });
                });
        }
    }

    fn draw_ui(&mut self, ctx: &egui::Context) {
        // Top panel: Tools and Quick Actions
        egui::TopBottomPanel::top("top_panel")
            .exact_height(80.0)
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::new(8.0, 8.0);
                    
                    // Title row
                    ui.heading("🎨 Ilumina");
                    
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        
                        // Drawing Tools
                        ui.group(|ui| {
                            ui.label("✏️ Tools:");
                            for tool in Tool::ALL {
                                let is_selected = self.current_tool == *tool;
                                let fill_color = if is_selected {
                                    egui::Color32::from_rgb(100, 150, 255)  // Light blue
                                } else {
                                    egui::Color32::from_rgb(100, 100, 100)  // Dark gray
                                };
                                
                                let button = egui::Button::new(format!("{}", tool.emoji()))
                                    .fill(fill_color)
                                    .min_size(egui::Vec2::new(50.0, 50.0));
                                
                                if ui.add(button).clicked() {
                                    self.current_tool = *tool;
                                }
                            }
                        });
                        
                        // History Actions
                        ui.group(|ui| {
                            ui.label("⏱️ History:");
                            
                            let can_undo = self.history.can_undo();
                            let undo_fill = if can_undo {
                                egui::Color32::from_rgb(100, 200, 100)  // Green
                            } else {
                                egui::Color32::from_rgb(80, 80, 80)  // Dark gray (disabled)
                            };
                            
                            let undo_button = egui::Button::new("↶ Undo")
                                .fill(undo_fill)
                                .min_size(egui::Vec2::new(60.0, 50.0));
                            
                            if ui.add(undo_button).clicked() && can_undo {
                                if let Some(entry) = self.history.undo() {
                                    self.canvas.restore(entry.buffer().to_vec());
                                }
                            }
                            
                            let can_redo = self.history.can_redo();
                            let redo_fill = if can_redo {
                                egui::Color32::from_rgb(100, 200, 100)  // Green
                            } else {
                                egui::Color32::from_rgb(80, 80, 80)  // Dark gray (disabled)
                            };
                            
                            let redo_button = egui::Button::new("↷ Redo")
                                .fill(redo_fill)
                                .min_size(egui::Vec2::new(60.0, 50.0));
                            
                            if ui.add(redo_button).clicked() && can_redo {
                                self.history.redo();
                                if let Some(entry) = self.history.current() {
                                    self.canvas.restore(entry.buffer().to_vec());
                                }
                            }
                            
                            ui.label(format!("{} states", self.history.size()));
                        });
                    });
                });
            });

        // Left panel: Color Palette
        egui::SidePanel::left("color_panel")
            .exact_width(90.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("🎨");
                    ui.separator();
                    
                    for (i, color) in self.palette.iter().enumerate() {
                        let is_selected = self.current_color == i;
                        let rgba = color.to_rgba();
                        let color32 = egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                        
                        let size = egui::Vec2::new(60.0, 60.0);
                        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
                        
                        // Draw color button with selection indicator
                        let border_color = if is_selected {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::GRAY
                        };
                        let border_width = if is_selected { 4.0_f32 } else { 1.0_f32 };
                        
                        ui.painter().rect_filled(rect, 4.0, color32);
                        ui.painter().rect_stroke(rect, 4.0, egui::Stroke::new(border_width, border_color));
                        
                        if response.clicked() {
                            self.current_color = i;
                        }
                    }
                });
            });

        // Bottom panel: Main Actions
        egui::TopBottomPanel::bottom("bottom_panel")
            .exact_height(70.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 15.0;
                    
                    // Clear button (New Sheet)
                    let clear_button = egui::Button::new("🗑️ CLEAR")
                        .fill(egui::Color32::from_rgb(255, 100, 100))  // Red
                        .min_size(egui::Vec2::new(100.0, 60.0));
                    
                    if ui.add(clear_button).clicked() {
                        self.canvas.clear();
                        self.history.push(HistoryEntry::new(
                            self.canvas.snapshot(),
                            800,
                            600,
                        ));
                    }
                    
                    // Save button
                    let save_button = egui::Button::new("💾 SAVE")
                        .fill(egui::Color32::from_rgb(100, 200, 100))  // Green
                        .min_size(egui::Vec2::new(100.0, 60.0));
                    
                    if ui.add(save_button).clicked() {
                        self.save_drawing();
                    }
                });
            });

        // Central panel: Canvas
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                if let Some(texture) = &self.texture {
                    ui.image(texture);
                } else {
                    ui.label("Loading canvas...");
                }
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

        // Draw save feedback popup
        self.draw_save_feedback(ctx);

        // Handle keyboard input for undo
        if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.ctrl) {
            if let Some(entry) = self.history.undo() {
                self.canvas.restore(entry.buffer().to_vec());
                self.update_texture(ctx);
            }
        }

        // Handle keyboard input for redo (Ctrl+Shift+Z)
        if ctx.input(|i| i.key_pressed(egui::Key::Z) && i.modifiers.ctrl && i.modifiers.shift) {
            if self.history.can_redo() {
                self.history.redo();
                if let Some(entry) = self.history.current() {
                    self.canvas.restore(entry.buffer().to_vec());
                    self.update_texture(ctx);
                }
            }
        }

        // Handle pointer input (drawing, bucket fill, picker)
        ctx.input(|input| {
            if let Some(pointer_pos) = input.pointer.latest_pos() {
                // Check if pointer is over canvas area
                // Canvas is in CentralPanel, roughly from (90, 80) to (1024, 698)
                if pointer_pos.x > 90.0 && pointer_pos.y > 80.0 && pointer_pos.y < 698.0 {
                    let canvas_x = ((pointer_pos.x - 90.0) * 800.0 / 934.0) as i32;
                    let canvas_y = ((pointer_pos.y - 80.0) * 600.0 / 618.0) as i32;

                    if canvas_x >= 0 && canvas_x < 800 && canvas_y >= 0 && canvas_y < 600 {
                        match self.current_tool {
                            // Brush: draw circles while dragging
                            Tool::Brush => {
                                if input.pointer.primary_down() {
                                    let current_color = self.palette[self.current_color % self.palette.len()];
                                    self.canvas.draw_circle(canvas_x, canvas_y, current_color);
                                    self.last_draw_pos = Some((canvas_x, canvas_y));
                                } else if self.last_draw_pos.is_some() {
                                    // Save to history when release
                                    self.history.push(HistoryEntry::new(
                                        self.canvas.snapshot(),
                                        800,
                                        600,
                                    ));
                                    self.last_draw_pos = None;
                                }
                            }

                            // Eraser: draw white circles
                            Tool::Eraser => {
                                if input.pointer.primary_down() {
                                    let white = crate::palette::Palette::WHITE;
                                    self.canvas.draw_circle(canvas_x, canvas_y, white);
                                    self.last_draw_pos = Some((canvas_x, canvas_y));
                                } else if self.last_draw_pos.is_some() {
                                    self.history.push(HistoryEntry::new(
                                        self.canvas.snapshot(),
                                        800,
                                        600,
                                    ));
                                    self.last_draw_pos = None;
                                }
                            }

                            // Bucket Fill: fill area on click
                            Tool::Bucket => {
                                if input.pointer.primary_clicked() {
                                    let current_color = self.palette[self.current_color % self.palette.len()];
                                    let (w, h) = self.canvas.dimensions();
                                    
                                    // Call flood_fill
                                    crate::flood_fill::flood_fill(
                                        self.canvas.buffer_mut(),
                                        w,
                                        h,
                                        canvas_x,
                                        canvas_y,
                                        current_color,
                                    );
                                    
                                    // Save to history
                                    self.history.push(HistoryEntry::new(
                                        self.canvas.snapshot(),
                                        800,
                                        600,
                                    ));
                                }
                            }

                            // Color Picker: sample color on click
                            Tool::Picker => {
                                if input.pointer.primary_clicked() {
                                    // Get the pixel color at this position
                                    if let Some(color) = self.sample_color_at(canvas_x, canvas_y) {
                                        // Find closest color in palette and select it
                                        let mut best_idx = 0;
                                        let mut best_distance = f32::MAX;
                                        
                                        for (i, palette_color) in self.palette.iter().enumerate() {
                                            let dist = color_distance(*palette_color, color);
                                            if dist < best_distance {
                                                best_distance = dist;
                                                best_idx = i;
                                            }
                                        }
                                        
                                        self.current_color = best_idx;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        // Update texture after drawing
        self.update_texture(ctx);

        // Request repaint to keep UI responsive
        ctx.request_repaint();
    }
}

/// Calculate Euclidean distance between two colors in RGB space.
fn color_distance(c1: PaletteColor, c2: PaletteColor) -> f32 {
    let dr = c1.r as f32 - c2.r as f32;
    let dg = c1.g as f32 - c2.g as f32;
    let db = c1.b as f32 - c2.b as f32;
    (dr * dr + dg * dg + db * db).sqrt()
}

