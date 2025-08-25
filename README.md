# Muybridge - Image-to-Video Converter

Simple Rust GUI application for converting image sequences into video files, based on FFmpeg.


<img width="1568" height="1069" alt="image" src="https://github.com/user-attachments/assets/2df8b28b-315b-431b-a247-8dfc69cf1b11" />



## Features

- **Flexible Resolution**: 720p, 1080p, 4K, or custom resolutions.
- **Variable Frame Rates**: common presets or custom framerate.
- **Bundled FFmpeg**: Self-contained distribution, no external dependencies
- **Real-time Telemetry**: Live status updates and progress monitoring
- **Cross-platform**: Windows, macOS, and Linux support

## Supported Formats

**Input**: JPEG, PNG, BMP, TIFF, WebP  
**Output**: MOV, MP4, AVI, MKV, WebM

## Quick Start

1. **Download**: Get the latest release or build from source
2. **Select Images**: Click "Select Source Folder" and choose your image sequence folder
3. **Configure Settings**: Choose resolution, frame rate, and output format
4. **Create Video**: Click "Create Video" - output saves to parent directory.

## Building from Source

```bash
# Install Rust: https://rustup.rs/
git clone <repository-url>
cd muybridge
cargo build --release
```

## Technical Details

- **GUI**: egui/eframe immediate-mode interface
- **Video Processing**: Bundled FFmpeg with automatic detection
- **Architecture**: Async processing with Tokio runtime
- **File Handling**: Native dialogs with cross-platform support

## Dependencies

### Rust Dependencies
- **eframe**: 0.28 - Cross-platform GUI framework
- **egui**: 0.28 - Immediate mode GUI library
- **tokio**: 1.0 - Async runtime with full features
- **rfd**: 0.14 - Native file dialogs
- **anyhow**: 1.0 - Error handling
- **image**: 0.25 - Image processing
- **walkdir**: 2.5 - Directory traversal
- **chrono**: 0.4 - Date and time handling
- **serde**: 1.0 - Serialization framework
- **serde_json**: 1.0 - JSON support
- **log**: 0.4 - Logging framework
- **env_logger**: 0.11 - Environment-based logging

### Bundled Software
- **FFmpeg**: 8.0-essentials (www.gyan.dev build)
  - Built with gcc 15.2.0 (MSYS2 project)
  - Includes H.264, H.265, VP9, AV1, and other codec support
  - GPU acceleration support (CUDA, AMF, VAAPI)

