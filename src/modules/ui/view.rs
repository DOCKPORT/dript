//! The one-page layout.

use iced::widget::{
    button, center, column, container, pick_list, progress_bar, row, svg, text, text_input,
};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Shadow, Theme, alignment::Horizontal,
};

use super::font::SEMIBOLD;
use super::scaling::{sp, spx};
use super::theme::{AMBER, CARD, DANGER, LINE, MUTED, SOFT, SUCCESS};
use super::{Format, Job, Message, State};

const LOGO: &[u8] = include_bytes!("../../../logo/drip't.svg");

pub fn view(state: &State) -> Element<'_, Message> {
    let header = container(
        column![
            svg(svg::Handle::from_memory(LOGO))
                .width(Length::Fixed(sp(180.0)))
                .height(Length::Fixed(sp(180.0))),
            label("Rare music, saved locally.", sp(16.0), SOFT),
        ]
        .spacing(sp(10.0))
        .align_x(Alignment::Center)
        .width(Length::Fill),
    );

    let link = text_input("Paste link of audio source", &state.link)
        .on_input(Message::LinkChanged)
        .padding(spx(12))
        .size(sp(15.0));

    let format = column![
        label("Format", sp(12.0), MUTED),
        pick_list(Format::ALL, Some(state.format), Message::FormatSelected)
            .text_size(sp(15.0))
            .padding(spx(10))
            .width(Length::Fill),
    ]
    .spacing(sp(6.0));

    let destination = column![
        label("Save to", sp(12.0), MUTED),
        row![
            text_input("~/Music", &state.destination)
                .on_input(Message::DestinationChanged)
                .padding(spx(12))
                .size(sp(15.0)),
            button(text("Browse").size(sp(14.0)))
                .padding([spx(12), spx(18)])
                .on_press(Message::BrowsePressed),
        ]
        .spacing(sp(8.0)),
    ]
    .spacing(sp(6.0));

    let (progress_value, stage, tone) = match &state.job {
        Job::Idle => (0.0, String::from("Ready"), Tone::Muted),
        Job::Downloading(percent) => (
            state.shown,
            format!("Downloading {percent:.0}%"),
            Tone::Muted,
        ),
        Job::Converting(percent) => (
            state.shown,
            format!("Converting {percent:.0}%"),
            Tone::Muted,
        ),
        Job::Done { path, title } => {
            let folder = path
                .parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default();
            (100.0, format!("Saved {title} to {folder}"), Tone::Success)
        }
        Job::Failed(error) => (0.0, error.message.clone(), Tone::Danger),
    };

    let mut status = column![
        container(
            progress_bar(0.0..=100.0, progress_value)
                .girth(Length::Fixed(sp(8.0)))
                .length(Length::Fill)
                .style(bar_style(tone)),
        )
        .width(Length::Fill),
        status_line(stage, tone),
    ]
    .spacing(sp(6.0));

    if let Job::Failed(error) = &state.job {
        let first = error.details.lines().next().unwrap_or("");
        if !first.is_empty() {
            status = status.push(status_line(first.to_owned(), Tone::Muted));
        }
    }

    let running = matches!(state.job, Job::Downloading(_) | Job::Converting(_));
    let label = if running { "Cancel" } else { "Download" };
    let action = if running {
        Message::CancelPressed
    } else {
        Message::DownloadPressed
    };

    let download = button(
        container(text(label).size(sp(16.0)).font(SEMIBOLD))
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .on_press(action)
    .width(Length::Fill)
    .padding(spx(14));

    let form = column![
        header,
        link,
        format,
        destination,
        status,
        download,
        footer(concat!("v", env!("CARGO_PKG_VERSION"))),
    ]
    .spacing(sp(14.0))
    .width(Length::Fill);

    center(
        container(form)
            .padding(spx(26))
            .width(Length::Fill)
            .style(card_style),
    )
    .padding(spx(20))
    .into()
}

fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD)),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: sp(14.0).into(),
        },
        ..container::Style::default()
    }
}

/// A single line of colored text.
fn label(value: &str, size: f32, color: Color) -> Element<'_, Message> {
    container(text(value).size(size))
        .style(move |_theme| container::Style {
            text_color: Some(color),
            ..container::Style::default()
        })
        .into()
}

/// A thin pipe: flat track, rounded ends, and a tone-colored fill.
fn bar_style(tone: Tone) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_theme| progress_bar::Style {
        background: Background::Color(LINE),
        bar: Background::Color(match tone {
            Tone::Muted => AMBER,
            Tone::Success => SUCCESS,
            Tone::Danger => DANGER,
        }),
        border: Border {
            color: LINE,
            width: 0.0,
            radius: sp(4.0).into(),
        },
    }
}

/// The status line color for a tone.
#[derive(Clone, Copy)]
enum Tone {
    Muted,
    Success,
    Danger,
}

fn status_line(value: String, tone: Tone) -> Element<'static, Message> {
    let color = match tone {
        Tone::Muted => MUTED,
        Tone::Success => SUCCESS,
        Tone::Danger => DANGER,
    };

    container(text(value).size(sp(12.0)))
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            text_color: Some(color),
            ..container::Style::default()
        })
        .into()
}

fn footer(version: &str) -> Element<'static, Message> {
    let label = container(text(version.to_owned()).size(sp(14.0))).style(muted_text);
    let dash = container(text(String::from("-")).size(sp(14.0))).style(muted_text);
    let link = button(text("GitHub").size(sp(14.0)))
        .style(link_style)
        .padding([0, 0])
        .on_press(Message::OpenRepository);

    container(
        row![label, dash, link]
            .spacing(sp(6.0))
            .align_y(iced::alignment::Vertical::Center),
    )
    .width(Length::Fill)
    .align_x(Horizontal::Center)
    .padding(iced::Padding {
        top: sp(12.0),
        ..iced::Padding::default()
    })
    .into()
}

fn muted_text(_theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(MUTED),
        ..container::Style::default()
    }
}

fn link_style(_theme: &Theme, status: button::Status) -> button::Style {
    let color = match status {
        button::Status::Hovered | button::Status::Pressed => AMBER,
        _ => MUTED,
    };

    button::Style {
        background: None,
        text_color: color,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    }
}
