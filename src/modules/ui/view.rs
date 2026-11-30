//! The one-page layout.

use iced::widget::{
    button, center, column, container, pick_list, progress_bar, row, svg, text, text_input,
};
use iced::{Alignment, Background, Border, Element, Length, Theme, alignment::Horizontal};

use super::font::SEMIBOLD;
use super::theme::{CARD, LINE, MUTED, SOFT};
use super::{Format, Message, State};

const LOGO: &[u8] = include_bytes!("../../../logo/drip't.svg");

pub fn view(state: &State) -> Element<'_, Message> {
    let header = container(
        column![
            svg(svg::Handle::from_memory(LOGO))
                .width(Length::Fixed(180.0))
                .height(Length::Fixed(180.0)),
            slogan("Rare music, saved locally."),
        ]
        .spacing(10)
        .align_x(Alignment::Center)
        .width(Length::Fill),
    );

    let link = text_input("Paste link of audio source", &state.link)
        .on_input(Message::LinkChanged)
        .padding(12)
        .size(15);

    let format = column![
        caption("Format"),
        pick_list(Format::ALL, Some(state.format), Message::FormatSelected).width(Length::Fill),
    ]
    .spacing(6);

    let destination = column![
        caption("Save to"),
        row![
            text_input("~/Music", &state.destination)
                .on_input(Message::DestinationChanged)
                .padding(12)
                .size(15),
            button(text("Browse").size(14))
                .padding([12, 18])
                .on_press(Message::BrowsePressed),
        ]
        .spacing(8),
    ]
    .spacing(6);

    let status = column![
        container(progress_bar(0.0..=100.0, 0.0)).width(Length::Fill),
        caption("Ready"),
    ]
    .spacing(6);

    let download = button(
        container(text("Download").size(16).font(SEMIBOLD))
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .on_press(Message::DownloadPressed)
    .width(Length::Fill)
    .padding(14);

    let form = column![
        header,
        link,
        format,
        destination,
        status,
        download,
        footer(concat!("v", env!("CARGO_PKG_VERSION"))),
    ]
    .spacing(14)
    .width(Length::Fill);

    center(
        container(form)
            .padding(26)
            .width(Length::Fill)
            .style(card_style),
    )
    .padding(20)
    .into()
}

fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CARD)),
        border: Border {
            color: LINE,
            width: 1.0,
            radius: 14.0.into(),
        },
        ..container::Style::default()
    }
}

fn caption(value: &str) -> Element<'_, Message> {
    container(text(value).size(12))
        .style(|_theme| container::Style {
            text_color: Some(MUTED),
            ..container::Style::default()
        })
        .into()
}

fn slogan(value: &str) -> Element<'_, Message> {
    container(text(value).size(16))
        .style(|_theme| container::Style {
            text_color: Some(SOFT),
            ..container::Style::default()
        })
        .into()
}

fn footer(value: &str) -> Element<'_, Message> {
    container(text(value).size(14))
        .width(Length::Fill)
        .align_x(Horizontal::Center)
        .padding(iced::Padding {
            top: 12.0,
            ..iced::Padding::default()
        })
        .style(|_theme| container::Style {
            text_color: Some(MUTED),
            ..container::Style::default()
        })
        .into()
}
