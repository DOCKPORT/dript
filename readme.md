# <p align="center"><img src="logo/drip't.svg" alt="DRIP'T" width="220"></p>



An appimage binary desktop application to download audio content from web sources (youtube, soundcloud etc).
The idea is for record music collectors, who dont have access to record stores and their taste is rare music. So having a local app, that allows you to download any rare song you find, is useful.


### Architecture:
- Rust
- GUI: Iced 
- yt-dlp (download engine) 
- ffmpeg (audio conversion).
- Appimage and docker for final binary.

#### General flow 
- One page UI layout
- Enter link of the audio you want to download. 
- Choose file format (WAV/MP3/FLAC)
- Download, convert and choose destination. 