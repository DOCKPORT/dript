//! The download and convert engine.
//!
//! One job runs two tools in order: yt-dlp downloads the best audio stream
//! into a temporary folder, then ffmpeg converts it to the chosen format.
//! Progress and the final path travel as [`Event`] values.

pub mod command;
pub mod error;
pub mod runner;
pub mod tools;

use std::path::PathBuf;

use iced::futures::{Sink, SinkExt, Stream};

use crate::modules::app_data_dir::TempJob;

pub use error::JobError;

/// Cover art shipped inside the binary. MP3 and FLAC carry it; WAV cannot.
const COVER: &[u8] = include_bytes!("../../../logo/art.jpg");

/// The audio format the user picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Mp3,
    Wav,
    Flac,
}

impl Format {
    pub const ALL: [Format; 3] = [Format::Mp3, Format::Wav, Format::Flac];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Mp3 => "mp3",
            Format::Wav => "wav",
            Format::Flac => "flac",
        }
    }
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

/// One download request, checked and ready to run.
#[derive(Debug, Clone)]
pub struct Request {
    pub url: String,
    pub format: Format,
    pub destination: PathBuf,
}

/// Information about the downloaded audio.
#[derive(Debug, Clone)]
pub struct Meta {
    pub title: String,
    /// Length in seconds, or zero when the source hides it.
    pub duration: f32,
    /// The temporary file.
    pub file: PathBuf,
}

/// A job update.
#[derive(Debug, Clone)]
pub enum Event {
    Downloading(f32),
    Converting(f32),
    Finished { path: PathBuf, title: String },
    Failed(JobError),
}

/// Check the user input and build a request.
pub fn request(url: &str, destination: &str, format: Format) -> Result<Request, JobError> {
    let url = url.trim();

    if url.is_empty() {
        return Err(JobError::simple("Paste a link first."));
    }

    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err(JobError::simple(
            "The link must start with http:// or https://.",
        ));
    }

    let destination = PathBuf::from(destination.trim());

    if !destination.is_dir() {
        return Err(JobError::simple("Choose a destination folder that exists."));
    }

    Ok(Request {
        url: url.to_string(),
        format,
        destination,
    })
}

/// Run a job as a stream of events.
pub fn job(request: Request) -> impl Stream<Item = Event> + Send + 'static {
    iced::stream::channel(
        64,
        move |mut output: iced::futures::channel::mpsc::Sender<Event>| async move {
            if let Err(error) = run(&request, &mut output).await {
                let _ = output.send(Event::Failed(error)).await;
            }
        },
    )
}

/// A missing tool error, with advice that fits the run mode.
fn missing_tool(name: &str) -> JobError {
    let details = if std::env::var_os("APPDIR").is_some() {
        "The AppImage is incomplete. Download it again."
    } else {
        "Install the tool, or run the AppImage build."
    };

    JobError::new(format!("{name} was not found."), details)
}

async fn run<S>(request: &Request, output: &mut S) -> Result<(), JobError>
where
    S: Sink<Event> + Unpin + Send,
{
    let temp = TempJob::create()
        .map_err(|error| JobError::new("Cannot create a temporary folder.", error.to_string()))?;

    let yt_dlp = tools::resolve("yt-dlp");
    let ffmpeg = tools::resolve("ffmpeg");

    for (name, tool) in [("yt-dlp", &yt_dlp), ("ffmpeg", &ffmpeg)] {
        if !tools::is_available(tool) {
            return Err(missing_tool(name));
        }
    }

    let ffmpeg_dir = ffmpeg
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());

    let meta = runner::download(&yt_dlp, ffmpeg_dir, request, temp.path(), output).await?;
    let final_path = runner::output_path(request, &meta);

    // Write the embedded cover into the job folder so ffmpeg can attach it.
    // A write failure only drops the artwork; the audio still converts.
    let cover_path = temp.path().join("cover.jpg");
    let cover = std::fs::write(&cover_path, COVER).ok().map(|_| cover_path);

    let _ = output.send(Event::Converting(0.0)).await;

    if let Err(error) = runner::convert(
        &ffmpeg,
        &meta.file,
        &final_path,
        request.format,
        &meta,
        cover.as_deref(),
        output,
    )
    .await
    {
        // A failed convert can leave a partial file. Remove it, so the folder
        // never holds a broken output.
        let _ = std::fs::remove_file(&final_path);
        return Err(error);
    }

    let _ = output
        .send(Event::Finished {
            path: final_path,
            title: meta.title,
        })
        .await;

    Ok(())
}
