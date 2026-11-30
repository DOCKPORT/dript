//! Colors and the window theme.
//!
//! The look is dark and warm: near-black surfaces, off-white text, and an
//! amber accent borrowed from old record labels.

use iced::theme::Palette;
use iced::{Color, Theme};

/// Window backdrop.
pub const CANVAS: Color = Color::from_rgb8(0x0E, 0x0E, 0x0E);
/// The card that holds the form.
pub const CARD: Color = Color::from_rgb8(0x1A, 0x1A, 0x1A);
/// Primary text.
pub const INK: Color = Color::from_rgb8(0xF2, 0xEF, 0xE9);
/// Labels and secondary text.
pub const MUTED: Color = Color::from_rgb8(0x9A, 0x93, 0x8A);
/// The slogan under the logo: brighter than [`MUTED`].
pub const SOFT: Color = Color::from_rgb8(0xD8, 0xD2, 0xC9);
/// Accent used for the main action and progress.
pub const AMBER: Color = Color::from_rgb8(0xE5, 0xA4, 0x4C);
/// Hairline borders.
pub const LINE: Color = Color::from_rgb8(0x2E, 0x2C, 0x29);
/// A finished job.
pub const SUCCESS: Color = Color::from_rgb8(0x7F, 0xB8, 0x6A);
/// A failed job.
pub const DANGER: Color = Color::from_rgb8(0xD1, 0x6B, 0x5A);

pub fn theme(_state: &super::State) -> Theme {
    Theme::custom(
        "Dript",
        Palette {
            background: CANVAS,
            text: INK,
            primary: AMBER,
            success: SUCCESS,
            warning: AMBER,
            danger: DANGER,
        },
    )
}
