//! Dript module tree.
//!
//! - `app_data_dir`: cache paths and temporary job folders.
//! - `desktop_entry`: AppImage desktop integration.
//! - `engine`: yt-dlp and ffmpeg jobs.
//! - `ui`: Iced application, theme, and the one-page layout.

pub mod app_data_dir;
pub mod desktop_entry;
pub mod engine;
pub mod ui;
