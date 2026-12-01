//! The window icon, built from the embedded logo.

use iced::window::{self, icon};
use image::imageops::FilterType;

const LOGO_PNG: &[u8] = include_bytes!("../../../logo/drip't.png");
const ICON_SIZE: u32 = 256;

/// Decode the logo and build a window icon.
///
/// Returns `None` when decoding fails, so a broken asset never stops start-up.
pub fn load() -> Option<window::Icon> {
    let image = image::load_from_memory(LOGO_PNG).ok()?.into_rgba8();
    let resized = image::imageops::resize(&image, ICON_SIZE, ICON_SIZE, FilterType::Lanczos3);

    icon::from_rgba(resized.into_raw(), ICON_SIZE, ICON_SIZE).ok()
}
