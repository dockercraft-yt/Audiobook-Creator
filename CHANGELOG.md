# Changelog

All notable changes to Audiobook Creator. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
the version number is in `VERSION`, `Cargo.toml` and `src-tauri/tauri.conf.json` (must match everywhere).

## [Unreleased]

### Added
- Screenshots (English, German, dark) in `README.md` and `README.de.md`, taken with made-up sample data.

### Planned
- Test the Windows installer on a real Windows; make sorting the file list by dragging reliable on Windows.
- Even smaller Docker image with an own minimal FFmpeg build (today 219 MB, about 211 MB of it Alpine's FFmpeg); would also simplify the GPL question.
- Decide how chapters should behave when files are added, removed or reordered.

## [0.1.1] – 2026-12-20

### Added
- New logo and app icon (headphones around an open book), favicon, logo in the header and on the login page, README banner.

### Changed
- Windows installer: the bundled FFmpeg is now a month-end build (n9.1-7-gb19b76de55, LGPL) that stays available upstream.

### Fixed
- The GitHub release no longer contains the AppImage build tools; its text explains which file to download.

## [0.1.0] – 2026-12-19

First working version. This software was written entirely with AI.

### Added

**Core (FFmpeg)**
- M4B creation from several source files: MP3, M4A, M4B, AAC, FLAC, OGG, Opus, WAV, WMA; folders are read recursively and sorted naturally.
- Encoding with **AAC-LC** (real M4B file, brand “M4B”), **Opus** (MP4 container) or **copy** without re-encoding; bitrate, mono/stereo and sample rate selectable.
  Mixed sources (sample rate, channels) are aligned automatically.
- **Chapters:** from source files, from text or a CUE sheet, from the chapters of an existing M4B, by online lookup.
- **Cover** (JPG/PNG) is embedded.
- **Tags:** title, album, author, album artist, narrator, year, genre, description, series and book number (`series`, `series-part`, `show`, `grouping`, `track`, movement atoms) and ASIN.
  The freeform tags are written by the app after encoding, because FFmpeg would otherwise drop the cover; a test ensures the audio stays bit-exact.
- **Online lookup** through the Audible catalog (search by title, author or ASIN, ten regions) and Audnexus (metadata, cover, chapters; optionally without the Audible intro). Translators and the like are filtered from the authors.
- Progress, cancel and error reporting (last FFmpeg lines); the output folder is checked first, half-finished files are removed on cancel or error.
- **Logging** with the level in `ABC_LOG`, optionally to a file; the desktop app writes a log file with simple rotation (from 5 MB).

**Interface** (one file `crates/server/web/index.html`, no framework or build step, light and dark)
- **English and German**, following the browser or system language, switchable in the header.
- Header, sidebar (source files), main area (book, chapters) and an always visible footer (encoding, output, “Create audiobook”).
- File list with sorting by dragging and ↑/↓, hint for mixed formats, “Remove all”; chapter table with live validation, “+ Chapter” and the menu “Generate chapters”.
- Online dialog with results, runtime comparison and selection of what to apply (metadata, cover, chapters, subtract intro).
- Progress line with remaining time, result line, cancel with confirmation; shortcuts Ctrl+O, Ctrl+F, Ctrl+Enter, Esc.
- Title suggestion from the folder name; with identical file names (e.g. CD1/CD2) the file row names the folder.

**Desktop app (Tauri)**
- Runs **without a server or network port**: the interface calls the program logic directly through a Tauri command. Native file dialogs, dragging files, folders, images and chapter files into the window.
- Linux AppImage, deb and rpm. Windows installer (NSIS) with a bundled, pinned FFmpeg 9.1 (LGPL, checksum verified). On Windows ffmpeg/ffprobe start without a console window.

**Docker web server**
- Own login page with session cookie (`HttpOnly`, `SameSite=Strict`, `Secure` over HTTPS), session expiry (`ABC_SESSION_HOURS`), delayed failed attempts, user `ABC_USER`, password `ABC_PASSWORD`/`ABC_PASSWORD_FILE`;
  `ABC_AUTH=off` disables the login completely. Basic auth stays available for scripts.
- **Signing out cancels running conversions** (only with a valid session). After reloading the page the interface shows a running job again; a second job on the same output file is rejected.
- **Picker dialog for server files** with breadcrumbs, multiple selection across folders, “All audio files”, the mark “in project” and the modes files, folder, cover and chapter file.
- File access can be restricted to `/data` (`ABC_ROOT`); `POST /api/<command>` requires JSON; the port is bound to `127.0.0.1` by default.
- Docker image with a statically built app on Alpine with FFmpeg: **219 MB**.

**Project**
- MIT license, third-party notices (`THIRD-PARTY-NOTICES.md`) and the license texts of the Rust libraries.
- Release workflow for AppImage, deb, rpm, Windows installer and Docker image (GHCR), triggered by a change of `VERSION`, with the sources of the GPL components.
- Everything builds in containers (`compose.dev.yml`, `Dockerfile.dev`, `Dockerfile.windows`); tests for core, server and online parser, including real encodes and the sign-in/cancel flow.

### Not included
- **HE-AAC** is not supported (would need `libfdk_aac`).
- No file upload in the browser: in Docker operation the audiobooks are already in `./data`.
- The total number of books in a series (“of X”) is not provided by Audible and is entered by hand.
- No macOS build.

### Known limitations
- The Windows installer is **unsigned** (SmartScreen warns) and has **not been started on a real Windows** yet; the installer downloads the WebView2 runtime if needed.
- Sessions and running jobs are kept in memory and are lost when the Docker container restarts.
