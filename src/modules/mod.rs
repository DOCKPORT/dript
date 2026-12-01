//! Dript module tree.
//!
//! - `app_data_dir`: cache paths and temporary job folders.
//! - `engine`: yt-dlp and ffmpeg jobs.
//! - `ui`: Iced application, theme, and the one-page layout.
//!
//! Later milestones add `desktop_entry` (AppImage integration).

pub mod app_data_dir;
pub mod engine;
pub mod ui;
