mod modules;

use iced::window;
use modules::ui::font;

fn main() -> iced::Result {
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
        size: iced::Size::new(460.0, 700.0),
        resizable: false,
        icon: modules::ui::icon::load(),
        ..window::Settings::default()
    })
    .centered()
    .subscription(modules::ui::subscription)
    .theme(modules::ui::theme)
    .run()
}
