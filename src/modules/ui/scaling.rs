//! Screen-size detection and UI scaling.
//!
//! The window is designed at 460 by 700 logical pixels. On small or HiDPI
//! screens that size does not fit, so one factor shrinks both the window and
//! every pixel value in the layout.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use iced::Size;

/// The design size, in logical pixels, before scaling.
pub const BASE_WIDTH: f32 = 460.0;
pub const BASE_HEIGHT: f32 = 700.0;

/// Share of the screen the window may use.
const SCREEN_SHARE: f32 = 0.85;

/// Floor for the factor, so the layout never becomes unreadable.
const MIN_FACTOR: f32 = 0.45;

/// The live scale factor and the values it derives from.
pub struct Scaling {
    factor_bits: AtomicU32,
    physical_width_bits: AtomicU32,
    physical_height_bits: AtomicU32,
    display_scale_bits: AtomicU32,
}

impl Scaling {
    /// The global instance, computed once from the screen size.
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<Scaling> = OnceLock::new();

        INSTANCE.get_or_init(|| {
            let (width, height) = physical_screen();
            let scale = dpi_scale();

            Scaling {
                factor_bits: AtomicU32::new(factor_from(width, height, scale).to_bits()),
                physical_width_bits: AtomicU32::new(width.to_bits()),
                physical_height_bits: AtomicU32::new(height.to_bits()),
                display_scale_bits: AtomicU32::new(scale.to_bits()),
            }
        })
    }

    /// Resolve the factor. Call this before the window is created.
    pub fn init() {
        Self::global();
    }

    /// The current scale factor.
    pub fn factor(&self) -> f32 {
        f32::from_bits(self.factor_bits.load(Ordering::Relaxed))
    }

    /// The physical screen size measured at start-up.
    fn physical(&self) -> (f32, f32) {
        (
            f32::from_bits(self.physical_width_bits.load(Ordering::Relaxed)),
            f32::from_bits(self.physical_height_bits.load(Ordering::Relaxed)),
        )
    }

    /// Apply the display scale reported by the window system.
    ///
    /// `Xft.dpi` is often absent, and then the first guess is wrong on a HiDPI
    /// screen. The window event carries the real factor, so the layout and the
    /// window are recomputed from it.
    pub fn set_display_scale(&self, scale: f32) {
        if scale <= 0.0 {
            return;
        }

        self.display_scale_bits
            .store(scale.to_bits(), Ordering::Relaxed);

        let (width, height) = self.physical();
        let factor = factor_from(width, height, scale);
        self.factor_bits.store(factor.to_bits(), Ordering::Relaxed);
    }

    /// Apply the logical monitor size reported by the window system.
    ///
    /// This is the most reliable source: it already includes the display
    /// scale, so no DPI guessing is involved.
    pub fn set_monitor_size(&self, width: f32, height: f32) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }

        let factor = ((width * SCREEN_SHARE) / BASE_WIDTH)
            .min((height * SCREEN_SHARE) / BASE_HEIGHT)
            .clamp(MIN_FACTOR, 1.0);

        self.factor_bits.store(factor.to_bits(), Ordering::Relaxed);
    }

    /// Recompute the factor from the real window size, in logical pixels.
    ///
    /// The window manager may hand back a smaller window than requested, and a
    /// display scale change can resize it later. Either case lands here.
    pub fn set_window_size(&self, width: f32, height: f32) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }

        let factor = (width / BASE_WIDTH)
            .min(height / BASE_HEIGHT)
            .clamp(MIN_FACTOR, 1.0);

        self.factor_bits.store(factor.to_bits(), Ordering::Relaxed);
    }

    /// The initial window size, in logical pixels.
    pub fn window_size(&self) -> Size {
        Size::new(BASE_WIDTH * self.factor(), BASE_HEIGHT * self.factor())
    }

    /// Scale one pixel value.
    pub fn sp(&self, value: f32) -> f32 {
        value * self.factor()
    }
}

/// Scale a pixel value to the current screen.
pub fn sp(value: f32) -> f32 {
    Scaling::global().sp(value)
}

/// Scale a pixel value and round it for the `u16` padding API.
pub fn spx(value: u16) -> u16 {
    Scaling::global().sp(f32::from(value)).round() as u16
}

/// The factor for a physical screen size and a display scale.
fn factor_from(physical_width: f32, physical_height: f32, scale: f32) -> f32 {
    let logical_width = physical_width / scale;
    let logical_height = physical_height / scale;

    ((logical_width * SCREEN_SHARE) / BASE_WIDTH)
        .min((logical_height * SCREEN_SHARE) / BASE_HEIGHT)
        .clamp(MIN_FACTOR, 1.0)
}

/// The desktop scale factor, from `Xft.dpi` when X resources are available.
fn dpi_scale() -> f32 {
    // Without an X11 display the tools below cannot answer, so skip them.
    if std::env::var_os("DISPLAY").is_none() {
        return 1.0;
    }

    if let Ok(output) = std::process::Command::new("xrdb").arg("-query").output() {
        let text = String::from_utf8_lossy(&output.stdout);

        for line in text.lines() {
            if let Some(value) = line.strip_prefix("Xft.dpi:")
                && let Ok(dpi) = value.trim().parse::<f32>()
                && dpi > 0.0
            {
                return (dpi / 96.0).max(0.5);
            }
        }
    }

    1.0
}

/// The physical screen size, preferring the work area.
fn physical_screen() -> (f32, f32) {
    #[cfg(target_os = "linux")]
    {
        // Without an X11 display there is nothing to query. Skip the spawns.
        if std::env::var_os("DISPLAY").is_none() {
            return (1920.0, 1080.0);
        }

        if let Ok(output) = std::process::Command::new("xprop")
            .args(["-root", "_NET_WORKAREA"])
            .output()
        {
            let text = String::from_utf8_lossy(&output.stdout);

            if let Some(dims) = text.split('=').nth(1) {
                let mut parts = dims.trim().split(',');
                let _x = parts.next();
                let _y = parts.next();

                if let (Some(width), Some(height)) = (parts.next(), parts.next())
                    && let (Ok(width), Ok(height)) =
                        (width.trim().parse::<f32>(), height.trim().parse::<f32>())
                {
                    return (width, height);
                }
            }
        }

        if let Ok(output) = std::process::Command::new("xrandr").output() {
            let text = String::from_utf8_lossy(&output.stdout);

            for line in text.lines() {
                let interesting = line.contains(" primary") || line.contains('*');
                if !interesting {
                    continue;
                }

                let resolution = line.split_whitespace().find(|part| {
                    part.contains('x') && part.chars().all(|c| c.is_ascii_digit() || c == 'x')
                });

                if let Some(resolution) = resolution {
                    let mut parts = resolution.split('x');

                    if let (Some(width), Some(height)) = (parts.next(), parts.next())
                        && let (Ok(width), Ok(height)) =
                            (width.parse::<f32>(), height.parse::<f32>())
                    {
                        return (width, height);
                    }
                }
            }
        }
    }

    (1920.0, 1080.0)
}
