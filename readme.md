<p align="center"><img src="logo/drip't.svg" alt="DRIP'T" width="220"></p>

<p align="center"><strong>Rare music, saved locally.</strong></p>

DRIP'T is a Linux desktop application for record collectors. Paste a link, pick a format, pick a folder, and the track lands on your disk. No account, no cloud, no library to manage.

## Status

Early development. All three formats work from a source build. The AppImage build comes next.

## Features

- One window, one page, no settings screen.
- MP3, WAV, and FLAC output.
- Download and conversion progress in one place.
- Cancel at any time. No partial file and no temporary folder remain.
- The track title becomes the file name and the title tag.

## Tech stack

| Part | Technology |
| --- | --- |
| Language | Rust |
| GUI | Iced 0.14 |
| Background jobs | Tokio |
| Download engine | yt-dlp |
| Audio conversion | FFmpeg |
| Interface font | Geist, embedded in the binary |
| Distribution | AppImage |

## How it works

1. Paste a link from YouTube, SoundCloud, or any site that yt-dlp supports.
2. Pick MP3, WAV, or FLAC.
3. Pick the destination folder. The field accepts a typed path too.
4. Press Download.
5. DRIP'T downloads the best audio stream, converts it, and saves one file.

## Output formats

| Format | Encoder | Result |
| --- | --- | --- |
| MP3 | libmp3lame, V0 | Lossy, about 245 kbps |
| WAV | pcm_s16le | Uncompressed, 16-bit |
| FLAC | flac | Lossless compression, 16-bit |

The sample rate comes from the source, usually 48 kHz. The source stream is lossy, so WAV and FLAC keep the decoded audio exactly. They do not restore quality.

## Distribution

DRIP'T releases will be available as an AppImage which means "one app = one file", which you can download and run on your Linux system while you don't need a package manager and nothing gets changed in your system.

AppImages are single-file applications that run on most Linux distributions. Download an application, make it executable, and run! No need to install. No system libraries or system preferences are altered. 

Unlike other applications, AppImages do not need to be installed before they can be used. However, they need to be marked as executable before they can be run. This is a Linux security feature.

More info on AppImage: https://appimage.org/

## Troubleshooting

The download engine is yt-dlp, and it changes often because sites change. If a download fails, first get the latest DRIP'T release: it ships a newer pinned yt-dlp. If the problem continues, open an issue with the link and the error text that the app shows.

## Credits

- [yt-dlp](https://github.com/yt-dlp/yt-dlp): Unlicense.
- [FFmpeg](https://ffmpeg.org/): GPL. The bundled build keeps its own terms.
- Geist font: SIL Open Font License 1.1.
- [Iced](https://iced.rs/): MIT.

## License

MIT. See [LICENSE](LICENSE). The bundled FFmpeg keeps its GPL terms.
