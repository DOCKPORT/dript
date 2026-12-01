//! The Dript user interface.
//!
//! The state, the message type, and the update function live here. The layout
//! lives in [`view`], and the colors and theme live in [`theme`].

use std::path::PathBuf;
use std::time::Duration;

use iced::task::Handle;
use iced::{Subscription, Task, window};

use crate::modules::engine::{self, Format, JobError};

mod theme;
mod view;

pub mod font;
pub mod icon;
pub mod scaling;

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
    /// Latest progress from the engine.
    target: f32,
    /// Progress shown on the bar, eased toward `target`.
    shown: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            link: String::new(),
            format: Format::Mp3,
            destination: default_destination(),
            job: Job::Idle,
            cancel: None,
            target: 0.0,
            shown: 0.0,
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
    Tick,
    OpenRepository,
    Resized(iced::Size),
    Rescaled(window::Id, f32),
    Opened(window::Id),
    MonitorSize(window::Id, Option<iced::Size>),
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
            state.target = 0.0;
            state.shown = 0.0;
            state.job = Job::Idle;
            Task::none()
        }
        Message::Job(event) => {
            apply(state, event);
            Task::none()
        }
        Message::Tick => {
            tick(state);
            Task::none()
        }
        Message::OpenRepository => {
            open_repository();
            Task::none()
        }
        Message::Resized(size) => {
            scaling::Scaling::global().set_window_size(size.width, size.height);
            Task::none()
        }
        Message::Rescaled(id, scale) => {
            let scaling = scaling::Scaling::global();
            scaling.set_display_scale(scale);

            // The first window was sized with a guessed scale. Resize it now
            // that the real display scale is known.
            window::resize(id, scaling.window_size())
        }
        Message::Opened(id) => Task::batch([
            window::monitor_size(id).map(move |size| Message::MonitorSize(id, size)),
            window::scale_factor(id).map(move |scale| Message::Rescaled(id, scale)),
        ]),
        Message::MonitorSize(id, size) => match size {
            Some(size) => {
                let scaling = scaling::Scaling::global();
                scaling.set_monitor_size(size.width, size.height);
                window::resize(id, scaling.window_size())
            }
            None => Task::none(),
        },
    }
}

/// Ease the shown bar value toward the latest engine value.
fn tick(state: &mut State) {
    let distance = state.target - state.shown;
    if distance.abs() < 0.5 {
        state.shown = state.target;
    } else {
        state.shown += distance * 0.2;
    }
}

/// Emit redraw ticks while a job runs, and follow window size and scale.
pub fn subscription(state: &State) -> Subscription<Message> {
    let window_events = iced::window::events().filter_map(|(id, event)| match event {
        window::Event::Resized(size) => Some(Message::Resized(size)),
        window::Event::Rescaled(scale) => Some(Message::Rescaled(id, scale)),
        window::Event::Opened { .. } => Some(Message::Opened(id)),
        _ => None,
    });

    let tick = if state.job.is_running() {
        iced::time::every(Duration::from_millis(16)).map(|_| Message::Tick)
    } else {
        Subscription::none()
    };

    Subscription::batch([window_events, tick])
}

/// Open the repository page in the user browser.
///
/// `xdg-open` covers most desktops. `gio open` is the fallback.
fn open_repository() {
    if !spawn_quiet("xdg-open", &[REPOSITORY]) {
        let _ = spawn_quiet("gio", &["open", REPOSITORY]);
    }
}

/// Spawn a program with no stdout or stderr.
///
/// The AppImage sets `LD_LIBRARY_PATH` to the bundled libraries. A system tool
/// started with that value can load the wrong libraries and fail, so the child
/// starts with a clean environment.
///
/// Returns whether the spawn worked.
fn spawn_quiet(program: &str, args: &[&str]) -> bool {
    std::process::Command::new(program)
        .args(args)
        .env_remove("LD_LIBRARY_PATH")
        .env_remove("LD_PRELOAD")
        .env_remove("APPDIR")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

fn apply(state: &mut State, event: engine::Event) {
    match event {
        engine::Event::Downloading(percent) => {
            if !matches!(state.job, Job::Downloading(_)) {
                state.shown = 0.0;
            }
            state.target = percent;
            state.job = Job::Downloading(percent);
        }
        engine::Event::Converting(percent) => {
            if !matches!(state.job, Job::Converting(_)) {
                state.shown = 0.0;
            }
            state.target = percent;
            state.job = Job::Converting(percent);
        }
        engine::Event::Finished { path, title } => {
            state.cancel = None;
            state.target = 100.0;
            state.shown = 100.0;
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
            state.target = 0.0;
            state.shown = 0.0;
            state.job = Job::Downloading(0.0);
            task
        }
        Err(error) => {
            state.target = 0.0;
            state.shown = 0.0;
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
