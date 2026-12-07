//! Main application state and UI for Ilumina.

use crate::{
    audio::AudioManager,
    canvas::Canvas,
    history::{HistoryEntry, UndoStack},
    palette::{Palette, PaletteColor},
    tools::Tool,
};
use egui::{ColorImage, TextureHandle};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg(target_arch = "wasm32")]
const DEFAULT_GALLERY_IMAGES: &[&str] = &[
    "Gemini_Generated_Image_tw9nettw9nettw9n.jpeg",
    "Gemini_Generated_Image_bxh6uebxh6uebxh6.jpeg",
    "Gemini_Generated_Image_3a2hf43a2hf43a2h.jpeg",
    "Gemini_Generated_Image_au1keyau1keyau1k.jpeg",
    "Gemini_Generated_Image_3ghuvc3ghuvc3ghu.jpeg",
    "Gemini_Generated_Image_s3wuf3s3wuf3s3wu.jpeg",
];

enum GallerySource {
    #[cfg(not(target_arch = "wasm32"))]
    Path(String),
    #[cfg(target_arch = "wasm32")]
    Bytes(Vec<u8>),
}

struct GalleryImage {
    name: String,
    source: GallerySource,
    thumbnail_rgba: Vec<u8>,
    thumbnail_texture: Option<TextureHandle>,
}

impl GalleryImage {
    #[cfg(not(target_arch = "wasm32"))]
    fn from_path(path: String) -> Result<Self, crate::image_loader::ImageError> {
        let bytes = std::fs::read(&path).map_err(|_| crate::image_loader::ImageError::FileNotFound)?;
        let name = std::path::Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("image")
            .to_string();
        let thumbnail_rgba = crate::image_loader::create_thumbnail(&bytes)?;

        Ok(Self {
            name,
            source: GallerySource::Path(path),
            thumbnail_rgba,
            thumbnail_texture: None,
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn from_bytes(
        name: String,
        bytes: Vec<u8>,
    ) -> Result<Self, crate::image_loader::ImageError> {
        let thumbnail_rgba = crate::image_loader::create_thumbnail(&bytes)?;

        Ok(Self {
            name,
            source: GallerySource::Bytes(bytes),
            thumbnail_rgba,
            thumbnail_texture: None,
        })
    }

    fn load_canvas_buffer(&self) -> Result<Vec<u8>, crate::image_loader::ImageError> {
        match &self.source {
            #[cfg(not(target_arch = "wasm32"))]
            GallerySource::Path(path) => crate::image_loader::load_and_scale_to_canvas(path),
            #[cfg(target_arch = "wasm32")]
            GallerySource::Bytes(bytes) => {
                crate::image_loader::load_and_scale_bytes_to_canvas(bytes)
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
enum PendingWebImage {
    Bundled(Result<GalleryImage, String>),
    Imported(Result<GalleryImage, String>),
    GalleryFinished,
}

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
    #[cfg(not(target_arch = "wasm32"))]
    outputs_dir_created: bool,
    // Animation state
    button_press_time: f32,
    pressed_button_id: Option<String>,
    color_select_time: f32,
    selected_color_idx: Option<usize>,
    // Cursor state
    cursor_pos: Option<egui::Pos2>,
    cursor_over_canvas: bool,
    // Store canvas position on screen for accurate coordinate mapping
    canvas_screen_rect: Option<egui::Rect>,
    // Audio system
    audio: AudioManager,
    // Image carousel state
    available_images: Vec<GalleryImage>,
    current_image_index: usize,
    gallery_loading: bool,
    gallery_error: Option<String>,
    #[cfg(target_arch = "wasm32")]
    pending_web_images:
        std::rc::Rc<std::cell::RefCell<Vec<PendingWebImage>>>,
    #[cfg(not(target_arch = "wasm32"))]
    pending_folder_pick: bool,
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

        #[allow(unused_mut)]
        let mut available_images: Vec<GalleryImage> = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        match crate::image_loader::list_images_in_dir("imgs") {
            Ok(paths) => {
                for path in paths {
                    match GalleryImage::from_path(path) {
                        Ok(image) => available_images.push(image),
                        Err(error) => eprintln!("Failed to prepare gallery image: {error}"),
                    }
                }
            }
            Err(error) => eprintln!("Failed to read the image gallery: {error}"),
        }

        // Pick a random image to load initially (if available)
        let mut canvas = canvas;
        let current_image_index = if !available_images.is_empty() {
            use std::collections::hash_map::RandomState;
            use std::hash::{BuildHasher, Hasher};
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_usize(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as usize)
                .unwrap_or(0));
            let random_idx = (hasher.finish() as usize) % available_images.len();
            
            // Load the random image
            match available_images[random_idx].load_canvas_buffer() {
                Ok(image_buffer) => canvas.load_image(image_buffer),
                Err(error) => eprintln!(
                    "Failed to load initial gallery image {}: {error}",
                    available_images[random_idx].name
                ),
            }
            
            random_idx
        } else {
            0
        };

        #[allow(unused_mut)]
        let mut app = Self {
            canvas,
            history,
            palette: Palette::COLORS.to_vec(),
            current_color: 2,  // Blue
            current_tool: Tool::Brush,
            texture: None,
            last_draw_pos: None,
            show_save_feedback: false,
            save_feedback_time: 0.0,
            #[cfg(not(target_arch = "wasm32"))]
            outputs_dir_created: false,
            button_press_time: 0.0,
            pressed_button_id: None,
            color_select_time: 0.0,
            selected_color_idx: None,
            cursor_pos: None,
            cursor_over_canvas: false,
            canvas_screen_rect: None,
            audio: AudioManager::new(),
            available_images,
            current_image_index,
            gallery_loading: cfg!(target_arch = "wasm32"),
            gallery_error: None,
            #[cfg(target_arch = "wasm32")]
            pending_web_images: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            #[cfg(not(target_arch = "wasm32"))]
            pending_folder_pick: false,
        };

        #[cfg(target_arch = "wasm32")]
        app.load_bundled_gallery();

        app
    }

    #[cfg(target_arch = "wasm32")]
    fn load_bundled_gallery(&self) {
        let pending_images = self.pending_web_images.clone();

        wasm_bindgen_futures::spawn_local(async move {
            for filename in DEFAULT_GALLERY_IMAGES {
                let result = async {
                    let response = gloo_net::http::Request::get(&format!("imgs/{filename}"))
                        .send()
                        .await
                        .map_err(|error| error.to_string())?;
                    if !response.ok() {
                        return Err(format!(
                            "Could not load {filename}: HTTP {}",
                            response.status()
                        ));
                    }

                    let bytes = response
                        .binary()
                        .await
                        .map_err(|error| error.to_string())?;
                    GalleryImage::from_bytes((*filename).to_string(), bytes)
                        .map_err(|error| format!("{filename}: {error}"))
                }
                .await;

                pending_images
                    .borrow_mut()
                    .push(PendingWebImage::Bundled(result));
            }

            pending_images
                .borrow_mut()
                .push(PendingWebImage::GalleryFinished);
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn open_browser_image_picker(&self) {
        let pending_images = self.pending_web_images.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let files = rfd::AsyncFileDialog::new()
                .set_title("Import images")
                .add_filter("Images", &["png", "jpg", "jpeg"])
                .pick_files()
                .await;

            if let Some(files) = files {
                for file in files {
                    let name = file.file_name();
                    let result = GalleryImage::from_bytes(name.clone(), file.read().await)
                        .map_err(|error| format!("{name}: {error}"));
                    pending_images
                        .borrow_mut()
                        .push(PendingWebImage::Imported(result));
                }
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn request_image_import(&mut self) {
        self.pending_folder_pick = true;
    }

    #[cfg(target_arch = "wasm32")]
    fn request_image_import(&self) {
        self.open_browser_image_picker();
    }

    #[cfg(target_arch = "wasm32")]
    fn receive_web_images(&mut self) {
        let pending = std::mem::take(&mut *self.pending_web_images.borrow_mut());
        let had_images = !self.available_images.is_empty();
        let mut first_imported_index = None;

        for message in pending {
            match message {
                PendingWebImage::Bundled(Ok(image)) => self.available_images.push(image),
                PendingWebImage::Imported(Ok(image)) => {
                    self.available_images.push(image);
                    first_imported_index.get_or_insert(self.available_images.len() - 1);
                }
                PendingWebImage::Bundled(Err(error))
                | PendingWebImage::Imported(Err(error)) => self.gallery_error = Some(error),
                PendingWebImage::GalleryFinished => self.gallery_loading = false,
            }
        }

        if let Some(index) = first_imported_index {
            self.load_carousel_image(index);
        } else if !had_images && !self.available_images.is_empty() {
            self.load_carousel_image(0);
        }
    }

    fn update_gallery_thumbnails(&mut self, ctx: &egui::Context) {
        for (index, image) in self.available_images.iter_mut().enumerate() {
            if image.thumbnail_texture.is_none() {
                let color_image = ColorImage::from_rgba_unmultiplied(
                    crate::image_loader::THUMBNAIL_SIZE,
                    &image.thumbnail_rgba,
                );
                image.thumbnail_texture = Some(ctx.load_texture(
                    format!("gallery_thumbnail_{index}"),
                    color_image,
                    Default::default(),
                ));
            }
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

    fn update_animations(&mut self, dt: f32) {
        // Update button press animation
        if self.button_press_time > 0.0 {
            self.button_press_time -= dt;
            if self.button_press_time <= 0.0 {
                self.pressed_button_id = None;
            }
        }
        
        // Update color select animation
        if self.color_select_time > 0.0 {
            self.color_select_time -= dt;
            if self.color_select_time <= 0.0 {
                self.selected_color_idx = None;
            }
        }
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
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            ui.heading("✓ Saved!");
                            ui.label("Your drawing was saved successfully");
                        }
                        #[cfg(target_arch = "wasm32")]
                        {
                            ui.heading("✓ Download started");
                            ui.label("Check your browser downloads");
                        }
                        ui.add_space(5.0);
                    });
                });
        }
    }

    fn draw_custom_cursor(&self, ctx: &egui::Context) {
        // Draw custom cursor overlay when over canvas
        if self.cursor_over_canvas {
            if let Some(cursor_pos) = self.cursor_pos {
                // Get brush radius in screen pixels
                // Canvas is 834 pixels wide on screen (924 - 90), 698 pixels tall
                // Actual canvas is 800x600
                let scale_x: f32 = 834.0 / 800.0;
                let scale_y: f32 = 698.0 / 600.0;
                
                // Current brush radius
                let brush_radius = self.canvas.brush_radius() as f32;
                let screen_radius = brush_radius * scale_x.max(scale_y);
                
                // Get current color
                let current_color = self.palette[self.current_color % self.palette.len()];
                let rgba = current_color.to_rgba();
                
                // Fully opaque cursor color (more visible)
                let cursor_color = egui::Color32::from_rgb(rgba[0], rgba[1], rgba[2]);
                
                // Semi-transparent outline color (white/light border for visibility)
                let outline_color = egui::Color32::WHITE;
                
                let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("cursor")));
                
                // Draw outer white/light border for better visibility against any background
                painter.circle_stroke(cursor_pos, screen_radius + 2.0, egui::Stroke::new(3.0_f32, outline_color));
                
                // Draw main circle with current color (filled with semi-transparency)
                painter.circle_filled(cursor_pos, screen_radius, egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], 200));
                
                // Draw circle outline with current color
                painter.circle_stroke(cursor_pos, screen_radius, egui::Stroke::new(2.5_f32, cursor_color));
                
                // Draw a larger center dot for reference (like a brush tip indicator)
                painter.circle_filled(cursor_pos, 4.0_f32, outline_color);
                painter.circle_filled(cursor_pos, 2.5_f32, cursor_color);
            }
        }
    }

    fn draw_ui(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("image_carousel_panel")
            .exact_height(60.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label("IMAGES");

                    let has_images = !self.available_images.is_empty();
                    if ui
                        .add_enabled(
                            has_images,
                            egui::Button::new("◀").min_size(egui::Vec2::new(32.0, 40.0)),
                        )
                        .clicked()
                    {
                        self.prev_carousel_image();
                    }

                    if ui
                        .add_enabled(
                            has_images,
                            egui::Button::new("▶").min_size(egui::Vec2::new(32.0, 40.0)),
                        )
                        .clicked()
                    {
                        self.next_carousel_image();
                    }

                    if has_images {
                        ui.label(format!(
                            "{}/{}",
                            self.current_image_index + 1,
                            self.available_images.len()
                        ));

                        egui::ScrollArea::horizontal()
                            .id_source("image_thumbnails")
                            .max_width((ui.available_width() - 100.0).max(0.0))
                            .max_height(44.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    for index in 0..self.available_images.len() {
                                        let (name, texture_id, selected) = {
                                            let image = &self.available_images[index];
                                            (
                                                image.name.clone(),
                                                image.thumbnail_texture.as_ref().map(TextureHandle::id),
                                                index == self.current_image_index,
                                            )
                                        };

                                        if let Some(texture_id) = texture_id {
                                            let response = ui.add(
                                                egui::ImageButton::new((
                                                    texture_id,
                                                    egui::vec2(
                                                        crate::image_loader::THUMBNAIL_SIZE[0] as f32,
                                                        crate::image_loader::THUMBNAIL_SIZE[1] as f32,
                                                    ),
                                                ))
                                                .selected(selected),
                                            );
                                            if response.on_hover_text(name).clicked() {
                                                self.load_carousel_image(index);
                                            }
                                        }
                                    }
                                });
                            });
                    } else if self.gallery_loading {
                        ui.label("Loading images...");
                    } else {
                        ui.label("Import images to start");
                    }

                    if let Some(error) = &self.gallery_error {
                        ui.label("⚠").on_hover_text(error);
                    }
                });
            });

        // Left panel: Color Palette
        egui::SidePanel::left("color_panel")
            .exact_width(108.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("C");
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .auto_shrink([false; 2])
                        .show(ui, |ui| {
                            egui::Grid::new("palette_grid")
                                .num_columns(2)
                                .spacing(egui::vec2(4.0, 4.0))
                                .show(ui, |ui| {
                                    for (i, color) in self.palette.iter().enumerate() {
                                        let is_selected = self.current_color == i;
                                        let rgba = color.to_rgba();
                                        let color32 = egui::Color32::from_rgba_unmultiplied(
                                            rgba[0], rgba[1], rgba[2], rgba[3],
                                        );
                                        let (rect, response) = ui.allocate_exact_size(
                                            egui::Vec2::splat(40.0),
                                            egui::Sense::click(),
                                        );

                                        let scale = if self.selected_color_idx == Some(i)
                                            && self.color_select_time > 0.0
                                        {
                                            let progress = 1.0 - self.color_select_time / 0.15;
                                            0.9 + progress * 0.1
                                        } else {
                                            1.0
                                        };
                                        let border_color = if is_selected {
                                            egui::Color32::WHITE
                                        } else {
                                            egui::Color32::GRAY
                                        };
                                        let border_width =
                                            if is_selected { 4.0_f32 } else { 1.0_f32 };
                                        let scaled_rect = egui::Rect::from_center_size(
                                            rect.center(), rect.size() * scale,
                                        );

                                        ui.painter().rect_filled(scaled_rect, 4.0, color32);
                                        ui.painter().rect_stroke(
                                            scaled_rect,
                                            4.0,
                                            egui::Stroke::new(border_width, border_color),
                                        );

                                        if response.clicked() {
                                            self.current_color = i;
                                            self.selected_color_idx = Some(i);
                                            self.color_select_time = 0.15;
                                            self.audio.play(crate::audio::SoundEffect::ColorSelect);
                                        }

                                        if i % 2 == 1 {
                                            ui.end_row();
                                        }
                                    }
                                });
                        });
                });
            });

        // Right panel: Tools and History
        egui::SidePanel::right("tools_panel")
            .exact_width(100.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    
                    // Drawing Tools
                    ui.label("TOOLS");
                    for tool in Tool::ALL {
                        let is_selected = self.current_tool == *tool;
                        let fill_color = if is_selected {
                            egui::Color32::from_rgb(100, 150, 255)  // Light blue
                        } else {
                            egui::Color32::from_rgb(100, 100, 100)  // Dark gray
                        };
                        
                        let button_id = format!("tool_{:?}", tool);
                        
                        let button = egui::Button::new(format!("{}", tool.emoji()))
                            .fill(fill_color)
                            .min_size(egui::Vec2::new(50.0, 50.0));
                        
                        let response = ui.add(button);
                        if response.clicked() {
                            self.current_tool = *tool;
                            self.pressed_button_id = Some(button_id);
                            self.button_press_time = 0.1;
                            self.audio.play(crate::audio::SoundEffect::ToolChange);
                        }
                    }
                    
                    ui.separator();
                    
                    // History Actions
                    ui.label("HISTORY");
                    
                    let can_undo = self.history.can_undo();
                    let undo_fill = if can_undo {
                        egui::Color32::from_rgb(100, 200, 100)  // Green
                    } else {
                        egui::Color32::from_rgb(80, 80, 80)  // Dark gray (disabled)
                    };
                    
                    let undo_button_id = "btn_undo";
                    let undo_button = egui::Button::new("↶")
                        .fill(undo_fill)
                        .min_size(egui::Vec2::new(50.0, 50.0));
                    
                    if ui.add(undo_button).clicked() && can_undo {
                        if let Some(entry) = self.history.undo() {
                            self.canvas.restore(entry.buffer().to_vec());
                        }
                        self.pressed_button_id = Some(undo_button_id.to_string());
                        self.button_press_time = 0.1;
                        self.audio.play(crate::audio::SoundEffect::Undo);
                    }
                    
                    let can_redo = self.history.can_redo();
                    let redo_fill = if can_redo {
                        egui::Color32::from_rgb(100, 200, 100)  // Green
                    } else {
                        egui::Color32::from_rgb(80, 80, 80)  // Dark gray (disabled)
                    };
                    
                    let redo_button_id = "btn_redo";
                    let redo_button = egui::Button::new("↷")
                        .fill(redo_fill)
                        .min_size(egui::Vec2::new(50.0, 50.0));
                    
                    if ui.add(redo_button).clicked() && can_redo {
                        self.history.redo();
                        if let Some(entry) = self.history.current() {
                            self.canvas.restore(entry.buffer().to_vec());
                        }
                        self.pressed_button_id = Some(redo_button_id.to_string());
                        self.button_press_time = 0.1;
                        self.audio.play(crate::audio::SoundEffect::ToolChange);
                    }
                    
                    ui.label(format!("{} st.", self.history.size()));
                    
                });
            });

        // Bottom panel: Main Actions
        egui::TopBottomPanel::bottom("bottom_panel")
            .exact_height(70.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 15.0;
                    
                    // Clear button (New Sheet)
                    let clear_button_id = "btn_clear";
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
                        self.pressed_button_id = Some(clear_button_id.to_string());
                        self.button_press_time = 0.1;
                        self.audio.play(crate::audio::SoundEffect::ToolChange);
                    }
                    // Save button
                    let save_button_id = "btn_save";
                    let save_button = egui::Button::new("SAVE")
                        .fill(egui::Color32::from_rgb(100, 200, 100))  // Green
                        .min_size(egui::Vec2::new(100.0, 60.0));
                    
                    if ui.add(save_button).clicked() {
                        self.save_drawing();
                        self.pressed_button_id = Some(save_button_id.to_string());
                        self.button_press_time = 0.1;
                        self.audio.play(crate::audio::SoundEffect::Save);
                    }
                    
                    // Import button - opens folder picker
                    let import_button_id = "btn_import";
                    let import_button = egui::Button::new("LOAD")
                        .fill(egui::Color32::from_rgb(100, 100, 255))  // Blue
                        .min_size(egui::Vec2::new(100.0, 60.0));
                    
                    if ui.add(import_button).clicked() {
                        self.request_image_import();
                        self.pressed_button_id = Some(import_button_id.to_string());
                        self.button_press_time = 0.1;
                        self.audio.play(crate::audio::SoundEffect::ToolChange);
                    }
                });
            });

        // Central panel: Canvas
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                if let Some(texture) = &self.texture {
                    // Get the exact position and size of the canvas on screen
                    let original_size = egui::vec2(
                        texture.size()[0] as f32,
                        texture.size()[1] as f32,
                    );
                    let available = ui.available_size().max(egui::Vec2::ZERO);
                    let scale = (available.x / original_size.x)
                        .min(available.y / original_size.y)
                        .min(1.0);
                    let (rect, _response) = ui.allocate_exact_size(
                        original_size * scale,
                        egui::Sense::click()
                    );
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    // Store the canvas rect for coordinate mapping
                    self.canvas_screen_rect = Some(rect);
                } else {
                    ui.label("Loading canvas...");
                }
            });
    }

    fn save_drawing(&mut self) {
        #[cfg(target_arch = "wasm32")]
        let result = self.save_drawing_to_browser();
        #[cfg(not(target_arch = "wasm32"))]
        let result = self.save_drawing_to_file();

        match result {
            Ok(()) => {
                self.gallery_error = None;
                self.show_save_feedback = true;
                self.save_feedback_time = 1.0;
            }
            Err(error) => {
                self.gallery_error = Some(format!("Could not save drawing: {error}"));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn save_drawing_to_file(&mut self) -> Result<(), String> {
        if !self.outputs_dir_created {
            std::fs::create_dir_all("outputs").map_err(|error| error.to_string())?;
            self.outputs_dir_created = true;
        }

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_secs();
        let filename = format!("outputs/ilumina_{timestamp}.png");
        let (width, height) = self.canvas.dimensions();

        image::save_buffer(
            &filename,
            self.canvas.buffer(),
            width as u32,
            height as u32,
            image::ColorType::Rgba8,
        )
        .map_err(|error| error.to_string())
    }

    #[cfg(target_arch = "wasm32")]
    fn save_drawing_to_browser(&self) -> Result<(), String> {
        let (width, height) = self.canvas.dimensions();
        let image = image::RgbaImage::from_raw(
            width as u32,
            height as u32,
            self.canvas.buffer().to_vec(),
        )
        .ok_or_else(|| "Canvas pixel buffer has invalid dimensions".to_string())?;
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut png, image::ImageFormat::Png)
            .map_err(|error| error.to_string())?;

        let bytes = js_sys::Uint8Array::from(png.get_ref().as_slice());
        let parts = js_sys::Array::new();
        parts.push(&bytes);
        let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)
            .map_err(|error| format!("{error:?}"))?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)
            .map_err(|error| format!("{error:?}"))?;

        let result = (|| {
            let document = web_sys::window()
                .and_then(|window| window.document())
                .ok_or_else(|| "Browser document is unavailable".to_string())?;
            let body = document
                .body()
                .ok_or_else(|| "Browser document body is unavailable".to_string())?;
            let anchor = document
                .create_element("a")
                .map_err(|error| format!("{error:?}"))?
                .dyn_into::<web_sys::HtmlAnchorElement>()
                .map_err(|error| format!("{error:?}"))?;
            anchor.set_href(&url);
            anchor.set_download(&format!("ilumina_{}.png", js_sys::Date::now() as u64));
            body.append_child(&anchor)
                .map_err(|error| format!("{error:?}"))?;
            anchor.click();
            body.remove_child(&anchor)
                .map_err(|error| format!("{error:?}"))?;
            Ok(())
        })();

        let revoke_result = web_sys::Url::revoke_object_url(&url)
            .map_err(|error| format!("{error:?}"));
        result.and(revoke_result)
    }

    fn load_carousel_image(&mut self, index: usize) {
        if let Some(image) = self.available_images.get(index) {
            match image.load_canvas_buffer() {
                Ok(image_buffer) => {
                    self.canvas.load_image(image_buffer);
                    self.current_image_index = index;
                    self.gallery_error = None;
                    self.history.push(HistoryEntry::new(
                        self.canvas.snapshot(),
                        800,
                        600,
                    ));
                    self.audio.play(crate::audio::SoundEffect::ColorSelect);
                }
                Err(error) => {
                    self.gallery_error = Some(format!("{}: {error}", image.name));
                }
            }
        }
    }

    fn next_carousel_image(&mut self) {
        if !self.available_images.is_empty() {
            let next_index = (self.current_image_index + 1) % self.available_images.len();
            self.load_carousel_image(next_index);
        }
    }

    fn prev_carousel_image(&mut self) {
        if !self.available_images.is_empty() {
            let prev_index = if self.current_image_index == 0 {
                self.available_images.len() - 1
            } else {
                self.current_image_index - 1
            };
            self.load_carousel_image(prev_index);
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
        let dt = ctx.input(|i| i.unstable_dt).min(0.016); // ~60 FPS

        #[cfg(target_arch = "wasm32")]
        self.receive_web_images();
        self.update_gallery_thumbnails(ctx);
        
        // Update animations
        self.update_animations(dt);
        
        // Update texture if needed
        if self.texture.is_none() {
            self.update_texture(ctx);
        }

        // Handle save feedback timer
        if self.show_save_feedback {
            self.save_feedback_time -= dt;
            if self.save_feedback_time <= 0.0 {
                self.show_save_feedback = false;
            }
        }

        // Handle folder picker
        #[cfg(not(target_arch = "wasm32"))]
        if self.pending_folder_pick {
            self.pending_folder_pick = false;
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                if let Ok(images) = crate::image_loader::list_images_in_dir(folder.to_str().unwrap_or("")) {
                    if !images.is_empty() {
                        self.available_images = images
                            .into_iter()
                            .filter_map(|path| match GalleryImage::from_path(path) {
                                Ok(image) => Some(image),
                                Err(error) => {
                                    eprintln!("Failed to prepare imported image: {error}");
                                    None
                                }
                            })
                            .collect();
                        self.current_image_index = 0;
                        self.update_gallery_thumbnails(ctx);
                        self.load_carousel_image(0);
                        self.audio.play(crate::audio::SoundEffect::ToolChange);
                    }
                }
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
                // Check if pointer is over canvas using the stored rect
                if let Some(canvas_rect) = self.canvas_screen_rect {
                    if canvas_rect.contains(pointer_pos) {
                        // Update cursor position for custom cursor rendering
                        self.cursor_pos = Some(pointer_pos);
                        self.cursor_over_canvas = true;
                        
                        // Calculate canvas coordinates from screen coordinates
                        let local_x = pointer_pos.x - canvas_rect.min.x;
                        let local_y = pointer_pos.y - canvas_rect.min.y;
                        
                        let canvas_x = (local_x * 800.0 / canvas_rect.width()) as i32;
                        let canvas_y = (local_y * 600.0 / canvas_rect.height()) as i32;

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
                                        
                                        self.audio.play(crate::audio::SoundEffect::FillBucket);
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
                    } else {
                        // Cursor left canvas area
                        self.cursor_over_canvas = false;
                    }
                } else {
                    // Canvas rect not yet available
                    self.cursor_over_canvas = false;
                }
            } else {
                // No pointer position available
                self.cursor_over_canvas = false;
            }
        });

        // Update texture after drawing
        self.update_texture(ctx);
        
        // Draw custom cursor overlay
        self.draw_custom_cursor(ctx);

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

