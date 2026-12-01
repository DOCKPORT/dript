//! The Dript user interface.
//!
//! The state, the message type, and the update function live here. The layout
//! lives in [`view`], and the colors and theme live in [`theme`].

use std::path::PathBuf;

use iced::Task;
use iced::task::Handle;

use crate::modules::engine::{self, Format, JobError};

mod theme;
mod view;

pub mod font;
pub mod icon;

pub use theme::theme;
pub use view::view;

/// Repository link shown in the window footer.
const REPOSITORY: &str = "https://github.com/DOCKPORT/dript";

/// Where the current job stands.
#[derive(Debug, Clone)]
pub enum Job {
    Idle,
    Downloading(f32),
    Converting(f32),
    Done { path: PathBuf, title: String },
    Failed(JobError),
}

impl Job {
    fn is_running(&self) -> bool {
        matches!(self, Job::Downloading(_) | Job::Converting(_))
    }
}

/// The application state.
pub struct State {
    link: String,
    format: Format,
    destination: String,
    job: Job,
    cancel: Option<Handle>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            link: String::new(),
            format: Format::Mp3,
            destination: default_destination(),
            job: Job::Idle,
            cancel: None,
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
    CancelPressed,
    Job(engine::Event),
    OpenRepository,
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
        Message::DownloadPressed => start(state),
        Message::CancelPressed => {
            if let Some(cancel) = state.cancel.take() {
                cancel.abort();
            }
            state.job = Job::Idle;
            Task::none()
        }
        Message::Job(event) => {
            apply(state, event);
            Task::none()
        }
        Message::OpenRepository => {
            open_repository();
            Task::none()
        }
    }
}

/// Open the repository page in the user browser.
///
/// `xdg-open` covers most desktops. `gio open` is the fallback.
fn open_repository() {
    let mut command = std::process::Command::new("xdg-open");
    command
        .arg(REPOSITORY)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    if command.spawn().is_err() {
        let _ = std::process::Command::new("gio")
            .arg("open")
            .arg(REPOSITORY)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

fn apply(state: &mut State, event: engine::Event) {
    match event {
        engine::Event::Downloading(percent) => state.job = Job::Downloading(percent),
        engine::Event::Converting(percent) => state.job = Job::Converting(percent),
        engine::Event::Finished { path, title } => {
            state.cancel = None;
            state.job = Job::Done { path, title };
        }
        engine::Event::Failed(error) => {
            state.cancel = None;
            state.job = Job::Failed(error);
        }
    }
}

fn start(state: &mut State) -> Task<Message> {
    if state.job.is_running() {
        return Task::none();
    }

    match engine::request(&state.link, &state.destination, state.format) {
        Ok(request) => {
            let (task, cancel) = Task::run(engine::job(request), Message::Job).abortable();
            state.cancel = Some(cancel);
            state.job = Job::Downloading(0.0);
            task
        }
        Err(error) => {
            state.job = Job::Failed(error);
            Task::none()
        }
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
