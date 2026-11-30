mod modules;

use modules::ui::font;

fn main() -> iced::Result {
    iced::application(
        modules::ui::State::default,
        modules::ui::update,
        modules::ui::view,
    )
    .title("DRIP'T")
    .font(font::REGULAR_BYTES)
    .font(font::SEMIBOLD_BYTES)
    .default_font(font::FONT)
    .window_size([460.0, 700.0])
    .resizable(false)
    .centered()
    .theme(modules::ui::theme)
    .run()
}

