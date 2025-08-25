use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct VideoSettings {
    pub resolution: Resolution,
    pub frame_rate: u32,
    pub output_format: OutputFormat,
    pub duration_per_image: f32, // seconds
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resolution {
    HD720,      // 1280x720
    HD1080,     // 1920x1080
    UHD4K,      // 3840x2160
    Custom(u32, u32), // width, height
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputFormat {
    MOV,
    MP4,
    AVI,
    MKV,
    WebM,
}

impl Resolution {
    pub fn to_string(&self) -> String {
        match self {
            Resolution::HD720 => "1280x720".to_string(),
            Resolution::HD1080 => "1920x1080".to_string(),
            Resolution::UHD4K => "3840x2160".to_string(),
            Resolution::Custom(w, h) => format!("{}x{}", w, h),
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            Resolution::HD720 => "720p HD".to_string(),
            Resolution::HD1080 => "1080p Full HD".to_string(),
            Resolution::UHD4K => "4K UHD".to_string(),
            Resolution::Custom(w, h) => format!("Custom ({}x{})", w, h),
        }
    }

    pub fn all_presets() -> Vec<Resolution> {
        vec![
            Resolution::HD720,
            Resolution::HD1080,
            Resolution::UHD4K,
        ]
    }
}

impl OutputFormat {
    pub fn extension(&self) -> &str {
        match self {
            OutputFormat::MOV => "mov",
            OutputFormat::MP4 => "mp4",
            OutputFormat::AVI => "avi",
            OutputFormat::MKV => "mkv",
            OutputFormat::WebM => "webm",
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            OutputFormat::MOV => "MOV (QuickTime)",
            OutputFormat::MP4 => "MP4 (MPEG-4)",
            OutputFormat::AVI => "AVI (Video Interleave)",
            OutputFormat::MKV => "MKV (Matroska)",
            OutputFormat::WebM => "WebM (Web Media)",
        }
    }

    pub fn codec(&self) -> &str {
        match self {
            OutputFormat::MOV | OutputFormat::MP4 | OutputFormat::AVI => "libx264",
            OutputFormat::MKV => "libx264",
            OutputFormat::WebM => "libvpx-vp9",
        }
    }

    pub fn all_formats() -> Vec<OutputFormat> {
        vec![
            OutputFormat::MOV,
            OutputFormat::MP4,
            OutputFormat::AVI,
            OutputFormat::MKV,
            OutputFormat::WebM,
        ]
    }
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            resolution: Resolution::HD1080,
            frame_rate: 24,
            output_format: OutputFormat::MOV,
            duration_per_image: 1.0 / 24.0, // 24fps default
        }
    }
}

pub struct VideoEncoder {
    settings: VideoSettings,
}

impl VideoEncoder {
    pub fn new(settings: VideoSettings) -> Self {
        Self { settings }
    }

    pub fn with_default_settings() -> Self {
        Self::new(VideoSettings::default())
    }

    /// Get all supported image files from a directory
    pub fn get_image_files(&self, source_dir: &Path) -> Result<Vec<PathBuf>> {
        let supported_extensions = ["jpg", "jpeg", "png", "bmp", "tiff", "tif", "webp"];
        
        let mut image_files = Vec::new();
        
        for entry in WalkDir::new(source_dir)
            .min_depth(1)
            .max_depth(1) // Only check immediate children, not subdirectories
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if let Some(extension) = entry.path().extension() {
                if let Some(ext_str) = extension.to_str() {
                    if supported_extensions.contains(&ext_str.to_lowercase().as_str()) {
                        image_files.push(entry.path().to_path_buf());
                    }
                }
            }
        }

        // Sort files naturally by name
        image_files.sort();
        
        if image_files.is_empty() {
            return Err(anyhow::anyhow!("No supported image files found in the directory"));
        }

        Ok(image_files)
    }

    /// Check if FFmpeg is available on the system or bundled with the app
    pub fn check_ffmpeg_available() -> bool {
        // First try bundled FFmpeg (next to executable for release builds)
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let bundled_ffmpeg = exe_dir.join("ffmpeg.exe");
                if bundled_ffmpeg.exists() {
                    return Command::new(&bundled_ffmpeg)
                        .arg("-version")
                        .output()
                        .map(|output| output.status.success())
                        .unwrap_or(false);
                }
            }
        }
        
        // For development builds (cargo run), check project dist folder
        if let Ok(current_dir) = std::env::current_dir() {
            let dev_ffmpeg = current_dir.join("dist").join("ffmpeg.exe");
            if dev_ffmpeg.exists() {
                return Command::new(&dev_ffmpeg)
                    .arg("-version")
                    .output()
                    .map(|output| output.status.success())
                    .unwrap_or(false);
            }
        }
        
        // Fall back to system FFmpeg
        Command::new("ffmpeg")
            .arg("-version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    /// Get the FFmpeg command path (bundled or system)
    pub fn get_ffmpeg_path() -> String {
        // First try bundled FFmpeg (next to executable for release builds)
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let bundled_ffmpeg = exe_dir.join("ffmpeg.exe");
                if bundled_ffmpeg.exists() {
                    return bundled_ffmpeg.to_string_lossy().to_string();
                }
            }
        }
        
        // For development builds (cargo run), check project dist folder
        if let Ok(current_dir) = std::env::current_dir() {
            let dev_ffmpeg = current_dir.join("dist").join("ffmpeg.exe");
            if dev_ffmpeg.exists() {
                return dev_ffmpeg.to_string_lossy().to_string();
            }
        }
        
        // Fall back to system FFmpeg
        "ffmpeg".to_string()
    }

    /// Convert images to video using FFmpeg
    pub async fn create_video(&self, source_dir: &Path, output_path: &Path) -> Result<()> {
        // Check if FFmpeg is available
        if !Self::check_ffmpeg_available() {
            return Err(anyhow::anyhow!(
                "FFmpeg is not installed or not found in PATH. Please install FFmpeg to use video conversion features."
            ));
        }

        // Get image files
        let image_files = self.get_image_files(source_dir)
            .context("Failed to find image files")?;

        if image_files.is_empty() {
            return Err(anyhow::anyhow!("No image files found in the source directory"));
        }

        // Create output path with correct extension
        let output_path_with_ext = output_path.with_extension(self.settings.output_format.extension());

        // Create a pattern for FFmpeg input
        // We'll use the image sequence input method
        let first_image = &image_files[0];
        let _parent_dir = first_image.parent()
            .ok_or_else(|| anyhow::anyhow!("Could not get parent directory"))?;

        // For now, we'll assume images are named sequentially or can be sorted
        // FFmpeg pattern approach
        if self.has_sequential_naming(&image_files) {
            let input_pattern = self.create_ffmpeg_pattern(&image_files)?;
            return self.create_video_with_pattern(&input_pattern, &output_path_with_ext).await;
        } else {
            // If not sequential, we'll need to create a file list
            return self.create_video_from_file_list(&image_files, &output_path_with_ext).await;
        }
    }

    /// Create video using FFmpeg pattern input
    async fn create_video_with_pattern(&self, input_pattern: &str, output_path: &Path) -> Result<()> {
        // Build FFmpeg command
        let mut cmd = Command::new(Self::get_ffmpeg_path());
        cmd.arg("-y") // Overwrite output file
            .arg("-r").arg(self.settings.frame_rate.to_string()) // Input frame rate
            .arg("-i").arg(input_pattern) // Input pattern
            .arg("-vf").arg(format!("scale={}", self.settings.resolution.to_string())) // Scale video
            .arg("-pix_fmt").arg("yuv420p") // Pixel format for compatibility
            .arg("-c:v").arg(self.settings.output_format.codec()) // Video codec
            .arg("-preset").arg("medium") // Encoding preset
            .arg("-crf").arg("18") // Quality (lower = better quality)
            .arg(output_path);

        // Add format-specific options
        match self.settings.output_format {
            OutputFormat::WebM => {
                cmd.arg("-b:v").arg("1M"); // Bitrate for WebM
            }
            _ => {}
        }

        // Execute command
        let output = cmd.output()
            .context("Failed to execute FFmpeg command")?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("FFmpeg failed: {}", stderr));
        }

        Ok(())
    }

    /// Create video from a file list (for non-sequential files)
    async fn create_video_from_file_list(&self, image_files: &[PathBuf], output_path: &Path) -> Result<()> {
        // Create a temporary file list for FFmpeg
        let temp_dir = std::env::temp_dir();
        let list_file_path = temp_dir.join("img2mov_filelist.txt");
        
        // Create file list content
        let mut file_list_content = String::new();
        for image_path in image_files {
            file_list_content.push_str(&format!(
                "file '{}'\nduration {}\n",
                image_path.to_string_lossy().replace('\\', "/"),
                self.settings.duration_per_image
            ));
        }
        
        // Write the last image duration
        if let Some(last_image) = image_files.last() {
            file_list_content.push_str(&format!(
                "file '{}'\n",
                last_image.to_string_lossy().replace('\\', "/")
            ));
        }

        // Write to temporary file
        std::fs::write(&list_file_path, file_list_content)
            .context("Failed to create temporary file list")?;

        // Build FFmpeg command using concat demuxer
        let mut cmd = Command::new(Self::get_ffmpeg_path());
        cmd.arg("-y") // Overwrite output file
            .arg("-f").arg("concat") // Use concat demuxer
            .arg("-safe").arg("0") // Allow unsafe file paths
            .arg("-i").arg(&list_file_path) // Input file list
            .arg("-vf").arg(format!("scale={}", self.settings.resolution.to_string())) // Scale video
            .arg("-pix_fmt").arg("yuv420p") // Pixel format
            .arg("-c:v").arg(self.settings.output_format.codec()) // Video codec
            .arg("-preset").arg("medium") // Encoding preset
            .arg("-crf").arg("18") // Quality
            .arg(output_path);

        // Add format-specific options
        match self.settings.output_format {
            OutputFormat::WebM => {
                cmd.arg("-b:v").arg("1M"); // Bitrate for WebM
            }
            _ => {}
        }

        // Execute command
        let output = cmd.output()
            .context("Failed to execute FFmpeg command")?;

        // Clean up temporary file
        let _ = std::fs::remove_file(&list_file_path);

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow::anyhow!("FFmpeg failed: {}", stderr));
        }

        Ok(())
    }

    /// Check if images have sequential naming (like img001.jpg, img002.jpg, etc.)
    fn has_sequential_naming(&self, image_files: &[PathBuf]) -> bool {
        // Simple heuristic: check if files have numeric patterns
        // This is a basic implementation - could be improved
        if image_files.len() < 2 {
            return false;
        }

        // For now, return false to use the file list method which is more reliable
        false
    }

    /// Create FFmpeg input pattern for sequential files
    fn create_ffmpeg_pattern(&self, _image_files: &[PathBuf]) -> Result<String> {
        // This would create patterns like "img%03d.jpg" for sequential files
        // For now, we'll use the file list method which is more reliable
        Err(anyhow::anyhow!("Sequential pattern not implemented, using file list method"))
    }

    pub fn get_settings(&self) -> &VideoSettings {
        &self.settings
    }

    pub fn update_settings(&mut self, settings: VideoSettings) {
        self.settings = settings;
    }
}
