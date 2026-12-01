//! Binary resolution, process control, and output parsing.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};

use iced::futures::{Sink, SinkExt};
use tokio::io::{AsyncBufReadExt, BufReader};

use super::command::{self, META_PREFIX, PROGRESS_PREFIX};
use super::error::JobError;
use super::{Event, Format, Meta, Request};

/// Resolve a tool binary.
///
/// Inside the AppImage (`APPDIR` set) only the bundled copy is used. A host
/// copy may be missing or outdated, and a release must stay reproducible.
/// Outside the AppImage: `PATH`, then the folder of the running executable,
/// then the bare name.
pub(crate) fn resolve(name: &str) -> PathBuf {
    if let Some(appdir) = std::env::var_os("APPDIR") {
        return Path::new(&appdir).join("usr/bin").join(name);
    }

    if on_path(name) {
        return PathBuf::from(name);
    }

    if let Ok(executable) = std::env::current_exe()
        && let Some(dir) = executable.parent()
    {
        let sibling = dir.join(name);
        if sibling.is_file() {
            return sibling;
        }
    }

    PathBuf::from(name)
}

/// Check that a resolved binary can run.
pub(crate) fn is_available(path: &Path) -> bool {
    if path.components().count() > 1 || path.is_absolute() {
        path.is_file()
    } else {
        on_path(&path.to_string_lossy())
    }
}

fn on_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(name))
                .any(|candidate| candidate.is_file())
        })
        .unwrap_or(false)
}

/// Download the best audio stream and report progress.
pub(crate) async fn download<S>(
    yt_dlp: &Path,
    ffmpeg_dir: Option<&Path>,
    request: &Request,
    temp_dir: &Path,
    output: &mut S,
) -> Result<Meta, JobError>
where
    S: Sink<Event> + Unpin + Send,
{
    let log_path = temp_dir.join("yt-dlp.log");
    let log = File::create(&log_path)
        .map_err(|error| JobError::new("Cannot create the job log.", error.to_string()))?;

    let mut process = command::yt_dlp(yt_dlp, ffmpeg_dir, &request.url, temp_dir);
    process.stdout(Stdio::piped()).stderr(log);
    process.kill_on_drop(true);

    let mut child = process
        .spawn()
        .map_err(|error| JobError::new("Cannot start yt-dlp.", error.to_string()))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| JobError::simple("yt-dlp gave no output."))?;
    let mut lines = BufReader::new(stdout).lines();
    let mut meta: Option<Meta> = None;

    loop {
        let line = match lines.next_line().await {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                return Err(JobError::new(
                    "Cannot read yt-dlp output.",
                    error.to_string(),
                ));
            }
        };

        if let Some(value) = line.strip_prefix(PROGRESS_PREFIX) {
            if let Some(percent) = parse_percent(value) {
                let _ = output.send(Event::Downloading(percent)).await;
            }
        } else if let Some(value) = line.strip_prefix(META_PREFIX) {
            meta = Some(parse_meta(value));
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|error| JobError::new("Cannot wait for yt-dlp.", error.to_string()))?;

    if !status.success() {
        return Err(tool_error("The download failed.", &log_path, status));
    }

    let mut meta = meta.ok_or_else(|| {
        JobError::new(
            "The source returned no audio information.",
            read_tail(&log_path),
        )
    })?;
    meta.file = find_download(temp_dir)?;

    Ok(meta)
}

/// Convert the temporary file and report progress.
pub(crate) async fn convert<S>(
    ffmpeg: &Path,
    input: &Path,
    output_path: &Path,
    format: Format,
    meta: &Meta,
    cover: Option<&Path>,
    output: &mut S,
) -> Result<(), JobError>
where
    S: Sink<Event> + Unpin + Send,
{
    let log_path = temp_dir_log(input);
    let log = File::create(&log_path)
        .map_err(|error| JobError::new("Cannot create the job log.", error.to_string()))?;

    let mut process = command::ffmpeg(ffmpeg, input, output_path, format, meta, cover);
    process.stdout(Stdio::piped()).stderr(log);
    process.kill_on_drop(true);

    let mut child = process
        .spawn()
        .map_err(|error| JobError::new("Cannot start ffmpeg.", error.to_string()))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| JobError::simple("ffmpeg gave no output."))?;
    let mut lines = BufReader::new(stdout).lines();

    loop {
        let line = match lines.next_line().await {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                return Err(JobError::new(
                    "Cannot read ffmpeg output.",
                    error.to_string(),
                ));
            }
        };

        if let Some(value) = line.strip_prefix("out_time_ms=")
            && let Ok(micros) = value.trim().parse::<f32>()
            && meta.duration > 0.0
        {
            let percent = (micros / 1_000_000.0 / meta.duration * 100.0).clamp(0.0, 100.0);
            let _ = output.send(Event::Converting(percent)).await;
        }
    }

    let status = child
        .wait()
        .await
        .map_err(|error| JobError::new("Cannot wait for ffmpeg.", error.to_string()))?;

    if !status.success() {
        return Err(tool_error("The conversion failed.", &log_path, status));
    }

    Ok(())
}

/// The final file path: the video title plus the format extension, with a
/// numeric suffix on a name clash.
pub(crate) fn output_path(request: &Request, meta: &Meta) -> PathBuf {
    let stem = sanitize(&meta.title);
    let extension = request.format.extension();

    let mut candidate = request.destination.join(format!("{stem}.{extension}"));
    let mut index = 2;
    while candidate.exists() {
        candidate = request
            .destination
            .join(format!("{stem} ({index}).{extension}"));
        index += 1;
    }

    candidate
}

fn temp_dir_log(input: &Path) -> PathBuf {
    input
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("ffmpeg.log")
}

fn find_download(temp_dir: &Path) -> Result<PathBuf, JobError> {
    let entries = fs::read_dir(temp_dir)
        .map_err(|error| JobError::new("Cannot read the temporary folder.", error.to_string()))?;

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("download.") && !name.ends_with(".part") && !name.ends_with(".ytdl") {
            return Ok(entry.path());
        }
    }

    Err(JobError::new(
        "The downloaded file is missing.",
        format!("Looked in {}", temp_dir.display()),
    ))
}

fn parse_percent(value: &str) -> Option<f32> {
    let cleaned = value.trim().trim_end_matches('%').trim();
    cleaned
        .parse::<f32>()
        .ok()
        .map(|percent| percent.clamp(0.0, 100.0))
}

fn parse_meta(value: &str) -> Meta {
    let mut parts = value.split('\t');
    let title = clean(parts.next(), "Unknown Title");
    let duration = parts
        .next()
        .and_then(|value| value.trim().parse::<f32>().ok())
        .unwrap_or(0.0);

    Meta {
        title,
        duration,
        file: PathBuf::new(),
    }
}

fn clean(value: Option<&str>, fallback: &str) -> String {
    match value.map(str::trim) {
        Some(text) if !text.is_empty() && text != "NA" => text.to_string(),
        _ => fallback.to_string(),
    }
}

fn tool_error(message: &str, log_path: &Path, status: ExitStatus) -> JobError {
    let code = status
        .code()
        .map(|code| code.to_string())
        .unwrap_or_else(|| String::from("signal"));
    let tail = read_tail(log_path);
    // Put the tool output first: the window shows the first line, and that
    // line must name the real cause, not the exit code.
    let details = if tail.is_empty() {
        format!("Exit status: {code}")
    } else {
        format!("{tail}\nExit status: {code}")
    };

    JobError::new(message, details)
}

fn read_tail(path: &Path) -> String {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(_) => return String::new(),
    };
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(20);

    lines[start..].join("\n")
}

fn sanitize(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|character| match character {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            control if control.is_control() => ' ',
            other => other,
        })
        .take(120)
        .collect();

    let trimmed = cleaned.trim().trim_matches('.').trim();

    if trimmed.is_empty() {
        String::from("Unknown")
    } else {
        trimmed.to_string()
    }
}
