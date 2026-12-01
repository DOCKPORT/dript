mod modules;

use iced::window;
use modules::ui::font;

fn main() -> iced::Result {
    // Resolve the scale factor before the window is created, so small and
    // HiDPI screens get a window that fits.
    modules::ui::scaling::Scaling::init();

    // Install or refresh the launcher entry when running as an AppImage.
    // Run it off the main thread so file writes never delay the window.
    std::thread::spawn(modules::desktop_entry::ensure);

    iced::application(
        modules::ui::State::default,
        modules::ui::update,
        modules::ui::view,
    )
    .title("DRIP'T")
    .font(font::REGULAR_BYTES)
    .font(font::SEMIBOLD_BYTES)
    .default_font(font::FONT)
    .window(window::Settings {
        size: modules::ui::scaling::Scaling::global().window_size(),
        // Resizable so the window can be corrected after the real monitor
        // size is known, and so the user can shrink it if needed.
        resizable: true,
        icon: modules::ui::icon::load(),
        ..window::Settings::default()
    })
    .centered()
    .subscription(modules::ui::subscription)
    .theme(modules::ui::theme)
    .run()
}
