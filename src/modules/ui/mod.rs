//! The Dript user interface.
//!
//! The state, the message type, and the update function live here. The layout
//! lives in [`view`], and the colors and theme live in [`theme`].

use iced::Task;

mod theme;
mod view;

pub mod font;

pub use theme::theme;
pub use view::view;

/// The audio format the user picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Mp3,
    Wav,
    Flac,
}

impl Format {
    pub(crate) const ALL: [Format; 3] = [Format::Mp3, Format::Wav, Format::Flac];
}

impl std::fmt::Display for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Format::Mp3 => "MP3",
            Format::Wav => "WAV",
            Format::Flac => "FLAC",
        })
    }
}

/// The application state.
pub struct State {
    link: String,
    format: Format,
    destination: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            link: String::new(),
            format: Format::Mp3,
            destination: default_destination(),
        }
    }
}

fn default_destination() -> String {
    match std::env::var_os("HOME") {
        Some(home) => format!("{}/Music", home.to_string_lossy()),
        None => String::from("~/Music"),
    }
}

/// Every user action the interface can send.
#[derive(Debug, Clone)]
pub enum Message {
    LinkChanged(String),
    FormatSelected(Format),
    DestinationChanged(String),
    BrowsePressed,
    DestinationPicked(Option<String>),
    DownloadPressed,
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::LinkChanged(link) => {
            state.link = link;
            Task::none()
        }
        Message::FormatSelected(format) => {
            state.format = format;
            Task::none()
        }
        Message::DestinationChanged(destination) => {
            state.destination = destination;
            Task::none()
        }
        Message::BrowsePressed => pick_folder(state.destination.clone()),
        Message::DestinationPicked(folder) => {
            if let Some(folder) = folder {
                state.destination = folder;
            }
            Task::none()
        }
        // Static milestone: this action has no behavior yet.
        Message::DownloadPressed => Task::none(),
    }
}

/// Open the desktop folder picker, starting at the current destination.
fn pick_folder(start: String) -> Task<Message> {
    Task::perform(
        rfd::AsyncFileDialog::new()
            .set_title("Choose a destination folder")
            .set_directory(start)
            .pick_folder(),
        |handle| Message::DestinationPicked(handle.map(|file| file.path().display().to_string())),
    )
}
