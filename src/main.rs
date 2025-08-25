use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;
use std::process::Command;

mod video_encoder;
use video_encoder::{VideoEncoder, VideoSettings, Resolution, OutputFormat};

fn main() -> Result<(), eframe::Error> {
    env_logger::init();
    
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Muybridge image-to-video converter"),
        ..Default::default()
    };

    eframe::run_native(
        "Muybridge image-to-video converter",
        options,
        Box::new(|_cc| Ok(Box::new(Img2MovApp::default()))),
    )
}

struct Img2MovApp {
    source_folder: Option<PathBuf>,
    debug_messages: Vec<String>,
    message_receiver: Option<mpsc::Receiver<String>>,
    message_sender: Option<mpsc::Sender<String>>,
    video_encoder: VideoEncoder,
    is_encoding: bool,
    image_count: Option<usize>,
    current_settings: VideoSettings,
    frame_rates: Vec<u32>,
    custom_width: String,
    custom_height: String,
    custom_frame_rate: String,
    is_custom_frame_rate: bool,
}

impl Default for Img2MovApp {
    fn default() -> Self {
        Self::new()
    }
}

impl Img2MovApp {
    fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        let current_settings = VideoSettings::default();
        Self {
            source_folder: None,
            debug_messages: Vec::new(),
            message_receiver: Some(receiver),
            message_sender: Some(sender),
            video_encoder: VideoEncoder::new(current_settings.clone()),
            is_encoding: false,
            image_count: None,
            current_settings,
            frame_rates: vec![1, 10, 12, 24, 25, 30, 50, 60],
            custom_width: "1920".to_string(),
            custom_height: "1080".to_string(),
            custom_frame_rate: "24".to_string(),
            is_custom_frame_rate: false,
        }
    }

    // Message handling
    fn process_messages(&mut self) {
        let mut messages_to_add = Vec::new();
        if let Some(receiver) = &self.message_receiver {
            while let Ok(message) = receiver.try_recv() {
                if message.starts_with("Selected folder:") {
                    if let Some(path_str) = message.strip_prefix("Selected folder: ") {
                        self.source_folder = Some(PathBuf::from(path_str));
                        self.image_count = None; // Reset count for new folder
                    }
                }
                messages_to_add.push(message);
            }
        }
        
        for message in messages_to_add {
            if message == "ENCODING_FINISHED" {
                self.is_encoding = false;
            } else {
                self.add_debug_message(message);
            }
        }
        
        // Count images when folder is selected
        if self.source_folder.is_some() && self.image_count.is_none() {
            self.count_images();
        }
    }

    fn add_debug_message(&mut self, message: String) {
        self.debug_messages.push(format!("[{}] {}", 
            chrono::Local::now().format("%H:%M:%S"), 
            message
        ));
        
        // Keep only the last 100 messages to prevent memory issues
        if self.debug_messages.len() > 100 {
            self.debug_messages.remove(0);
        }
    }

    fn render_debug_message(&self, ui: &mut egui::Ui, message: &str) {
        if let Some(bracket_end) = message.find("] ") {
            let timestamp = &message[1..bracket_end];
            let content = &message[bracket_end + 2..];
            
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(egui::Color32::LIGHT_GRAY, 
                    egui::RichText::new(format!("[{}]", timestamp)).size(14.0));
                
                let (color, size) = self.get_message_style(content);
                ui.colored_label(color, egui::RichText::new(content).size(size));
            });
        } else {
            let (color, size) = self.get_message_style(message);
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(color, egui::RichText::new(message).size(size));
            });
        }
    }

    fn get_message_style(&self, content: &str) -> (egui::Color32, f32) {
        if content.starts_with("✅") || content.contains("successfully") || content.contains("FFmpeg found") {
            (egui::Color32::LIGHT_GREEN, 15.0)
        } else if content.starts_with("❌") || content.starts_with("ERROR") || content.contains("failed") {
            (egui::Color32::LIGHT_RED, 15.0)
        } else if content.starts_with("Selected folder") || content.contains("Opening") {
            (egui::Color32::from_rgb(173, 216, 230), 14.0) // Light blue
        } else {
            (egui::Color32::WHITE, 14.0)
        }
    }

    // UI rendering methods
    fn render_header(&self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add_space(30.0); // Increased from 10px to 30px
                ui.label(egui::RichText::new("Muybridge").size(24.0).strong()
                    .color(egui::Color32::from_rgb(200, 200, 255)));
            });
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add_space(30.0); // Increased from 10px to 30px
                ui.label(egui::RichText::new("Image-to-Video Encoder").size(18.0)
                    .color(egui::Color32::LIGHT_GRAY));
            });
        });
        ui.add_space(20.0);
    }

    fn render_folder_selection(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add_space(20.0); // Added 20px padding
                if ui.add(egui::Button::new("📁 Select Source Folder")
                    .min_size(egui::vec2(180.0, 40.0))).clicked() {
                    self.select_folder();
                }
                
                ui.add_space(10.0);
                
                if self.source_folder.is_some() && self.image_count.is_some() {
                    if ui.add(egui::Button::new("📂 Open Source Folder")
                        .min_size(egui::vec2(180.0, 40.0))).clicked() {
                        self.open_source_folder();
                    }
                }
            });
            
            ui.add_space(10.0);
            
            ui.horizontal(|ui| {
                ui.add_space(20.0); // Added 20px padding
                if let Some(folder) = &self.source_folder {
                    ui.label(format!("📁 {}", folder.display()));
                } else {
                    ui.colored_label(egui::Color32::GRAY, "No folder selected");
                }
            });
            
            ui.add_space(8.0);
            
            if let Some(count) = self.image_count {
                ui.horizontal(|ui| {
                    ui.add_space(20.0); // Added 20px padding
                    ui.colored_label(egui::Color32::LIGHT_BLUE, 
                        egui::RichText::new(format!("🖼️ {} images found", count)).size(18.0));
                });
            }
        });
    }

    fn render_video_settings(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding
            ui.label(egui::RichText::new("Video Settings").size(20.0).strong());
        });
        ui.add_space(20.0);

        // Resolution
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding
            ui.label("Resolution:");
            ui.add_space(10.0);
            egui::ComboBox::from_label("")
                .selected_text(self.current_settings.resolution.display_name())
                .width(180.0)
                .show_ui(ui, |ui| {
                    for resolution in Resolution::all_presets() {
                        ui.selectable_value(&mut self.current_settings.resolution, resolution,
                            resolution.display_name());
                    }
                    // Add custom resolution option
                    ui.selectable_value(&mut self.current_settings.resolution, 
                        Resolution::Custom(1920, 1080), "Custom Resolution");
                });
        });

        // Show custom resolution inputs if custom is selected
        if matches!(self.current_settings.resolution, Resolution::Custom(_, _)) {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(130.0); // Increased from 90px to 110px (90 + 20)
                ui.label("Width:");
                ui.add_space(5.0);
                if ui.add(egui::TextEdit::singleline(&mut self.custom_width)
                    .desired_width(80.0)).changed() {
                    if let Ok(width) = self.custom_width.parse::<u32>() {
                        if let Ok(height) = self.custom_height.parse::<u32>() {
                            self.current_settings.resolution = Resolution::Custom(width, height);
                        }
                    }
                }
                
                ui.add_space(10.0);
                ui.label("Height:");
                ui.add_space(5.0);
                if ui.add(egui::TextEdit::singleline(&mut self.custom_height)
                    .desired_width(80.0)).changed() {
                    if let Ok(height) = self.custom_height.parse::<u32>() {
                        if let Ok(width) = self.custom_width.parse::<u32>() {
                            self.current_settings.resolution = Resolution::Custom(width, height);
                        }
                    }
                }
            });
            
            // Update the text fields when switching to custom resolution
            if let Resolution::Custom(w, h) = self.current_settings.resolution {
                self.custom_width = w.to_string();
                self.custom_height = h.to_string();
            }
        }

        ui.add_space(15.0);

        // Frame rate
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding
            ui.label("Frame Rate:");
            ui.add_space(10.0);
            let selected_text = if self.is_custom_frame_rate {
                format!("Custom ({} fps)", self.custom_frame_rate)
            } else {
                format!("{} fps", self.current_settings.frame_rate)
            };
            
            egui::ComboBox::from_label(" ")
                .selected_text(selected_text)
                .width(150.0)
                .show_ui(ui, |ui| {
                    // Standard frame rates
                    for &fps in &self.frame_rates {
                        if ui.selectable_value(&mut self.current_settings.frame_rate, fps,
                            format!("{} fps", fps)).clicked() {
                            self.current_settings.duration_per_image = 1.0 / fps as f32;
                            self.is_custom_frame_rate = false;
                        }
                    }
                    // Custom frame rate option
                    if ui.selectable_label(self.is_custom_frame_rate, "Custom Frame Rate").clicked() {
                        self.is_custom_frame_rate = true;
                        if let Ok(fps) = self.custom_frame_rate.parse::<u32>() {
                            self.current_settings.frame_rate = fps;
                            self.current_settings.duration_per_image = 1.0 / fps as f32;
                        }
                    }
                });
        });

        // Show custom frame rate input if custom is selected
        if self.is_custom_frame_rate {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.add_space(120.0); // Increased from 100px to 120px (100 + 20)
                ui.label("Custom FPS:");
                ui.add_space(5.0);
                if ui.add(egui::TextEdit::singleline(&mut self.custom_frame_rate)
                    .desired_width(80.0)).changed() {
                    if let Ok(fps) = self.custom_frame_rate.parse::<u32>() {
                        if fps > 0 && fps <= 1000 { // Reasonable limits
                            self.current_settings.frame_rate = fps;
                            self.current_settings.duration_per_image = 1.0 / fps as f32;
                        }
                    }
                }
            });
        }

        ui.add_space(15.0);

        // Output format
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding
            ui.label("Output Format:");
            ui.add_space(10.0);
            egui::ComboBox::from_label("  ")
                .selected_text(self.current_settings.output_format.display_name())
                .width(200.0)
                .show_ui(ui, |ui| {
                    for format in OutputFormat::all_formats() {
                        ui.selectable_value(&mut self.current_settings.output_format, format,
                            format.display_name());
                    }
                });
        });
    }

    fn render_action_buttons(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding
            let button_text = if self.is_encoding { "🔄 Encoding..." } else { "🎬 Create Video" };
            
            if ui.add_enabled(self.source_folder.is_some() && !self.is_encoding,
                egui::Button::new(button_text).min_size(egui::vec2(180.0, 40.0))).clicked() {
                self.start_encoding();
            }

            if self.source_folder.is_some() {
                ui.add_space(10.0);
                if ui.add(egui::Button::new("📁 Open Output Folder")
                    .min_size(egui::vec2(180.0, 40.0))).clicked() {
                    self.open_output_folder();
                }
            }
        });
    }

    fn render_debug_terminal(&self, ui: &mut egui::Ui) {
        ui.add_space(20.0); // Added 20px top spacing to move everything down
        ui.horizontal(|ui| {
            ui.add_space(20.0); // Added 20px padding to match left panel
            ui.label(egui::RichText::new("Telemetry").size(20.0).strong());
        });
        ui.add_space(10.0);
        
        // Add left margin and let ScrollArea use full available space
        let available_rect = ui.available_rect_before_wrap();
        let content_rect = egui::Rect::from_min_size(
            available_rect.min + egui::vec2(20.0, 0.0), // Add 20px left offset
            egui::vec2(available_rect.width() - 20.0, available_rect.height() - 50.0)
        );
        
        ui.allocate_ui_at_rect(content_rect, |ui| {
            egui::ScrollArea::vertical()
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::BLACK)
                        .inner_margin(15.0)
                        .show(ui, |ui| {
                            if self.debug_messages.is_empty() {
                                ui.colored_label(egui::Color32::GRAY, 
                                    "System messages will appear here...");
                            } else {
                                for message in &self.debug_messages {
                                    self.render_debug_message(ui, message);
                                }
                            }
                        });
                });
        });
    }

    fn select_folder(&mut self) {
        if let Some(sender) = &self.message_sender {
            let sender_clone = sender.clone();
            thread::spawn(move || {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title("Select Source Folder")
                    .pick_folder()
                {
                    let _ = sender_clone.send(format!("Selected folder: {}", folder.display()));
                } else {
                    let _ = sender_clone.send("Folder selection cancelled".to_string());
                }
            });
        }
    }

    fn count_images(&mut self) {
        if let Some(folder) = &self.source_folder {
            match self.video_encoder.get_image_files(folder) {
                Ok(files) => {
                    self.image_count = Some(files.len());
                    self.add_debug_message(format!("Found {} image files", files.len()));
                }
                Err(e) => {
                    self.image_count = None;
                    self.add_debug_message(format!("Error counting images: {}", e));
                }
            }
        }
    }

    fn start_encoding(&mut self) {
        if let (Some(source_folder), Some(sender)) = (&self.source_folder, &self.message_sender) {
            let source_folder = source_folder.clone();
            let sender_clone = sender.clone();
            let encoder = VideoEncoder::new(self.current_settings.clone());
            
            self.is_encoding = true;
            self.add_debug_message("Starting video encoding...".to_string());

            thread::spawn(move || {
                let output_filename = format!("output.{}", encoder.get_settings().output_format.extension());
                let output_path = source_folder.parent()
                    .unwrap_or(&source_folder)
                    .join(output_filename);

                let _ = sender_clone.send("Checking FFmpeg availability...".to_string());
                
                if !VideoEncoder::check_ffmpeg_available() {
                    let _ = sender_clone.send("ERROR: FFmpeg not found! Please install FFmpeg and add it to your PATH.".to_string());
                    let _ = sender_clone.send("ENCODING_FINISHED".to_string());
                    return;
                }

                let _ = sender_clone.send("FFmpeg found, starting conversion...".to_string());
                let _ = sender_clone.send(format!(
                    "Settings: {}@{}fps, {}",
                    encoder.get_settings().resolution.display_name(),
                    encoder.get_settings().frame_rate,
                    encoder.get_settings().output_format.display_name()
                ));

                // Use tokio runtime for async operation
                let rt = tokio::runtime::Runtime::new().unwrap();
                match rt.block_on(encoder.create_video(&source_folder, &output_path)) {
                    Ok(()) => {
                        let _ = sender_clone.send(format!("✅ Video created successfully: {}", output_path.display()));
                    }
                    Err(e) => {
                        let _ = sender_clone.send(format!("❌ Encoding failed: {}", e));
                    }
                }
                
                let _ = sender_clone.send("ENCODING_FINISHED".to_string());
            });
        }
    }

    fn open_source_folder(&mut self) {
        if let Some(folder) = &self.source_folder {
            let folder_path = folder.clone();
            
            // Use a thread to avoid blocking the UI
            thread::spawn(move || {
                // On Windows, use 'explorer' to open the folder
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("explorer")
                        .arg(&folder_path)
                        .spawn();
                }
                
                // On macOS, use 'open'
                #[cfg(target_os = "macos")]
                {
                    let _ = Command::new("open")
                        .arg(&folder_path)
                        .spawn();
                }
                
                // On Linux, try common file managers
                #[cfg(target_os = "linux")]
                {
                    let _ = Command::new("xdg-open")
                        .arg(&folder_path)
                        .spawn()
                        .or_else(|_| {
                            Command::new("nautilus")
                                .arg(&folder_path)
                                .spawn()
                        })
                        .or_else(|_| {
                            Command::new("dolphin")
                                .arg(&folder_path)
                                .spawn()
                        });
                }
            });
            
            self.add_debug_message(format!("Opening folder: {}", folder.display()));
        }
    }

    fn open_output_folder(&mut self) {
        if let Some(folder) = &self.source_folder {
            // Get the parent directory where the output video will be saved
            let output_folder = folder.parent().unwrap_or(folder).to_path_buf();
            let output_folder_display = output_folder.display().to_string();
            
            // Use a thread to avoid blocking the UI
            thread::spawn(move || {
                // On Windows, use 'explorer' to open the folder
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("explorer")
                        .arg(&output_folder)
                        .spawn();
                }
                
                // On macOS, use 'open'
                #[cfg(target_os = "macos")]
                {
                    let _ = Command::new("open")
                        .arg(&output_folder)
                        .spawn();
                }
                
                // On Linux, try common file managers
                #[cfg(target_os = "linux")]
                {
                    let _ = Command::new("xdg-open")
                        .arg(&output_folder)
                        .spawn()
                        .or_else(|_| {
                            Command::new("nautilus")
                                .arg(&output_folder)
                                .spawn()
                        })
                        .or_else(|_| {
                            Command::new("dolphin")
                                .arg(&output_folder)
                                .spawn()
                        });
                }
            });
            
            self.add_debug_message(format!("Opening output folder: {}", output_folder_display));
        }
    }
}

impl eframe::App for Img2MovApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_messages();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                // Left panel - Main controls
                ui.allocate_ui_with_layout(
                    egui::vec2(600.0, ui.available_height()),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        self.render_header(ui);
                        self.render_folder_selection(ui);
                        ui.add_space(20.0);
                        self.render_video_settings(ui);
                        self.render_action_buttons(ui);
                        ui.add_space(10.0);
                    },
                );

                ui.separator();

                // Right panel - Debug terminal
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), ui.available_height()),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| self.render_debug_terminal(ui),
                );
            });
        });

        ctx.set_visuals(egui::Visuals::dark());
        ctx.request_repaint();
    }
}
