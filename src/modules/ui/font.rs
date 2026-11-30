//! Geist font faces, embedded in the binary.
//!
//! Two weights ship: Regular for body text and SemiBold for headings, the
//! wordmark, and the main action. The faces come from `Font/geist-font/`, which
//! carries the OFL license.

use iced::Font;
use iced::font::{Family, Stretch, Style, Weight};

/// The family name as stored inside the font files.
pub const FAMILY: &str = "Geist";

/// Body text.
pub const REGULAR: Font = Font {
    family: Family::Name(FAMILY),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// Headings and the main action.
pub const SEMIBOLD: Font = Font {
    family: Family::Name(FAMILY),
    weight: Weight::Semibold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

/// The default font of the application.
pub const FONT: Font = REGULAR;

pub const REGULAR_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/Font/geist-font/Geist/ttf/Geist-Regular.ttf"
));

pub const SEMIBOLD_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/Font/geist-font/Geist/ttf/Geist-SemiBold.ttf"
));
