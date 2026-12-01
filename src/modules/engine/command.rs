//! Pure command builders. No I/O and no process start.

use std::path::Path;

use tokio::process::Command;

use super::{Format, Meta};

/// Marker for progress lines on standard output.
pub(crate) const PROGRESS_PREFIX: &str = "DRIP_PROGRESS:";
/// Marker for the metadata line on standard output.
pub(crate) const META_PREFIX: &str = "DRIP_META:";

/// Build the yt-dlp command that downloads the best audio stream.
///
/// The temporary file always starts with `download.`, so the runner can find
/// it after the process ends.
pub(crate) fn yt_dlp(
    binary: &Path,
    ffmpeg_dir: Option<&Path>,
    url: &str,
    temp_dir: &Path,
) -> Command {
    let mut command = Command::new(binary);

    command
        .arg("-f")
        .arg("bestaudio/best")
        .arg("--no-playlist")
        .arg("--newline")
        .arg("--progress")
        .arg("--no-simulate")
        .arg("--no-warnings")
        .arg("--progress-template")
        .arg(format!(
            "download:{PROGRESS_PREFIX}%(progress._percent_str)s"
        ))
        .arg("--print")
        .arg(format!("{META_PREFIX}%(title)s\t%(duration)s"))
        .arg("-o")
        .arg(temp_dir.join("download.%(ext)s"))
        .arg("--")
        .arg(url);

    if let Some(dir) = ffmpeg_dir {
        command.arg("--ffmpeg-location").arg(dir);
    }

    command
}

/// Build the ffmpeg command that converts the temporary file.
///
/// When `cover` is present, the image is attached as cover art. WAV is
/// excluded: RIFF cannot hold an attached picture.
pub(crate) fn ffmpeg(
    binary: &Path,
    input: &Path,
    output: &Path,
    format: Format,
    meta: &Meta,
    cover: Option<&Path>,
) -> Command {
    let mut command = Command::new(binary);

    command.arg("-nostdin").arg("-y").arg("-i").arg(input);

    let cover = cover.filter(|_| !matches!(format, Format::Wav));

    if let Some(cover) = cover {
        command.arg("-i").arg(cover);
    }

    command.arg("-progress").arg("pipe:1").arg("-nostats");

    if cover.is_some() {
        command
            .args(["-map", "0:a", "-map", "1:v"])
            .args(["-c:v", "copy"])
            .args(["-disposition:v", "attached_pic"])
            .args(["-metadata:s:v", "title=Album cover"])
            .args(["-metadata:s:v", "comment=Cover (front)"]);
    } else {
        command.arg("-vn");
    }

    match format {
        Format::Mp3 => {
            command.args(["-c:a", "libmp3lame", "-q:a", "0", "-id3v2_version", "3"]);
        }
        Format::Wav => {
            command.args(["-c:a", "pcm_s16le"]);
        }
        Format::Flac => {
            command.args([
                "-c:a",
                "flac",
                "-compression_level",
                "8",
                "-sample_fmt",
                "s16",
            ]);
        }
    }

    command
        .arg("-metadata")
        .arg(format!("title={}", meta.title))
        .arg(output);

    command
}
