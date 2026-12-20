# Audiobook Creator

![Audiobook Creator](assets/banner.svg)

**English** · [Deutsch](README.de.md)

> 🤖 **This software was written entirely with AI** (Claude Code by Anthropic) – code, user interface and documentation. Use at your own risk.

Creates **M4B audiobooks** from individual audio files: with chapters, cover and clean tags (title, author, narrator, series/book number, ASIN),
efficiently encoded with a selectable codec and bitrate. Runs as a **desktop app** (Linux, Windows) and as a **Docker web server**.

The same user interface and program logic are behind both variants; desktop and Docker differ only in how files are chosen.
The interface is available in **English and German** (follows the browser or system language, switchable in the header).

## Features

- **Sources:** several files or whole folders (MP3, M4A, M4B, AAC, FLAC, OGG, Opus, WAV, WMA), sorted naturally (“2” before “10”), order changeable by dragging or ↑/↓.
  Mixed formats (sample rate, channels) are aligned automatically when encoding.
- **Chapters:**
  - from the source files (titles from the file tags or the file name),
  - from text (“00:12:30 Chapter 1”) or a CUE sheet, also from .cue/.txt files,
  - from the existing chapters of an M4B,
  - by **online lookup** (Audible catalog + Audnexus) with names and times, optionally without the roughly 4 s long Audible intro.
  Chapters can be edited freely (start time, title, add, delete); the interface warns at once if a chapter lies beyond the end or the first one does not start at 0.
- **Cover:** JPG or PNG, embedded; on request taken straight from the online lookup.
- **Tags in the M4B:** title, album, author, album artist, narrator (`composer`), year, genre (default “Audiobook”), description, **series** (`series`, `series-part`, `show`, `grouping`,
  `track` “book/total”, movement atoms for Apple players) and **ASIN** (`asin`).
- **Encoding:** AAC-LC (a real M4B file), Opus (in an MP4 container, does not play in Apple Books) or **copy** without re-encoding (needs identical source formats).
  Bitrate 32–192 kbps, mono/stereo and sample rate selectable, estimated file size, progress with remaining time, cancel with confirmation.
- **Online lookup:** search by title, author or ASIN in the regions de, us, uk, fr, it, es, ca, au, jp, in. The Audnexus interface is unofficial and may change.

## Quick start

### Docker
```
cp .env.example .env        # enter the credentials and set ABC_AUTH=on for the login (see below)
mkdir -p data               # source and target files live here
docker compose up -d
```
Then open http://localhost:8080. `compose.yml` uses the ready-made image `ghcr.io/dockercraft-yt/audiobook-creator:latest` (x86_64 only, about 220 MB).
To update: `docker compose pull && docker compose up -d`.

To build the image from source instead, replace the `image:` line in `compose.yml` with `build: .` and run `docker compose up -d --build`.

### Desktop
- **Linux:** AppImage, deb or rpm from the releases (or built yourself, see “Builds”). FFmpeg must be installed on the system.
- **Windows:** installer from the releases (or built yourself); FFmpeg is included. The installer is not signed (SmartScreen warns) and has not been tested on a real Windows yet.
- **macOS:** not available.

## Running with Docker

**Files:** put the audiobooks into the folder `./data` (`/data` in the container). In the browser, “Files …”, “Folder …”, the empty cover and “Open chapter file …” open a
picker dialog for server files: breadcrumb navigation, multiple selection with check boxes (also across folders), “All audio files in this folder”, files already added are marked
“in project”. After “Add” the file list is up to date at once. There is no upload from your own computer.

**Sign-in:** a login page (user and password) appears when you open the app. The session then lasts for a fixed time
and expires; “Sign out” (top right) ends it immediately.

| | Default | Set in `.env` |
|---|---|---|
| Login on/off | `on` | `ABC_AUTH` (`off` disables the login completely, a password that is set is ignored) |
| User | `admin` | `ABC_USER` |
| Password | – (empty = **no protection**) | `ABC_PASSWORD` (or `ABC_PASSWORD_FILE` with a Docker secret) |
| Session length | 12 hours from sign-in | `ABC_SESSION_HOURS` |

- User name and password must both match (case sensitive). Wrong input is delayed.
- **Signing out cancels a running conversion** (the interface asks first). If you reload the page during a conversion, the footer shows progress and “Cancel” again.
  A second job on the same output file is rejected.
- Sessions and running jobs are kept in memory: restarting the container ends both. **Do not restart the container while converting.**
- Behind an HTTPS reverse proxy (header `X-Forwarded-Proto: https`) the cookie is additionally marked `Secure`.
- Scripts can use basic auth: `curl -u admin:PASSWORD -H 'Content-Type: application/json' -d '{}' http://localhost:8080/api/browse`.
- With `ABC_AUTH=off` or without a password the interface is unprotected; the port is therefore only reachable locally (`127.0.0.1:8080`) by default.
  **The template `.env.example` deliberately ships `ABC_AUTH=off`:** if you copy it, there is no login at first. For the login set `ABC_AUTH=on` and enter a password
  (the server's default without this variable is `on`).

## Desktop app

The desktop app (Tauri) has **no server and no network port**: the interface calls the program logic directly through the Tauri command `api`.
You choose files with the native dialogs of the operating system; files, folders, images and chapter files can also be dragged into the window.

- **Log file:** Linux `~/.local/share/io.github.audiobook-creator/logs/`, Windows `%LOCALAPPDATA%\io.github.audiobook-creator\logs`. Level via `ABC_LOG`.
- **FFmpeg:** on Windows `ffmpeg` and `ffprobe` are next to the program file. On Linux the app uses the system's FFmpeg (the deb/rpm packages depend on it).

## Interface

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/main-dark.png">
  <img src="docs/screenshots/main.png" alt="Main window with the sample book “The Fog Tower”: source files, book metadata, chapters and encoding settings">
</picture>

In the Docker variant the buttons open a dialog to choose files on the server:

![Dialog for choosing audio files on the server](docs/screenshots/file-picker.png)

Header with title and total duration · **source files** on the left · **book** (cover and metadata) and **chapters** on the right · **encoding and output** with the button “Create audiobook” at the bottom.
While encoding, a progress line replaces the footer; errors, “Done” and “Cancelled” appear there as a line. Light and dark follow the system.

Shortcuts: **Ctrl+O** add files · **Ctrl+F** online lookup · **Ctrl+Enter** create audiobook · **Esc** closes menu and dialogs.

The interface specification is in [docs/ui/LAYOUT-SPEC.md](docs/ui/LAYOUT-SPEC.md), the clickable prototype in [docs/ui/layout-mockup.html](docs/ui/layout-mockup.html).

## Environment variables

| Variable | Meaning |
|---|---|
| `ABC_BIND` | server address (default local `127.0.0.1:8080`, in the Docker image `0.0.0.0:8080`) |
| `ABC_ROOT` | restricts the server's file access to one folder (`/data` in the Docker image) |
| `ABC_AUTH` | `on` (default) or `off` – switch the login on/off |
| `ABC_USER` | user name (default `admin`) |
| `ABC_PASSWORD` / `ABC_PASSWORD_FILE` | password, or a file containing it (Docker secret); empty = no protection |
| `ABC_SESSION_HOURS` | lifetime of a sign-in in hours (default 12) |
| `ABC_LOG`, `ABC_LOG_FILE` | log level (`info`, `debug`, …) and an additional server log file |
| `ABC_FFMPEG`, `ABC_FFPROBE` | paths to `ffmpeg`/`ffprobe` if they are not on the search path |

## Development (everything in containers)

Nothing is installed on the host, everything runs in Docker (`compose.dev.yml`):
```
docker compose -f compose.dev.yml run --rm dev cargo test --workspace
docker compose -f compose.dev.yml run --rm dev cargo build --workspace       # before manual tests with target/debug/*
docker compose -f compose.dev.yml run --rm dev cargo run -p audiobook_server  # ABC_BIND=0.0.0.0:8080 for access from the host
```
The tests cover real encodes (cover, tags, mixed sources, Opus, copy), that the audio is unchanged by the extra tags, and sign-in, session expiry and cancelling on sign-out.

### Builds
```
docker build -t audiobook-creator .                         # Docker image
# Linux AppImage into dist/:
docker compose -f compose.dev.yml run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 dev sh -c \
  'cd src-tauri && /cargo/bin/cargo-tauri tauri build --bundles appimage && cp /work/target/release/bundle/appimage/*.AppImage /work/dist/'
./scripts/build-windows.sh                 # Windows installer (cross-build in a container) into dist/
```
The Windows build (`Dockerfile.windows`, `cargo-xwin`, NSIS) downloads the Microsoft Windows SDK on the first run, plus an LGPL FFmpeg pinned to 9.1 and verified by checksum
(`scripts/fetch-ffmpeg.sh <target>`, stored in `src-tauri/binaries/`).

### Releases
The workflow `.github/workflows/release.yml` publishes when `VERSION` changes on `main`: AppImage, deb, rpm, Windows installer (GitHub release) and the Docker image (GHCR),
together with the license notices and the sources of the GPL components. A pull request to `main` builds everything as a dry run without publishing.
For a new version change `VERSION`, the three `Cargo.toml` files, `src-tauri/tauri.conf.json` and the section in `CHANGELOG.md` together.

### Project layout
| Path | Content |
|---|---|
| `crates/core` | FFmpeg core: reading, chapters, encoding, extra tags, online lookup |
| `crates/server` | shared program logic (`api.rs`), HTTP server with sign-in, the web UI `web/index.html` (one file, no build step) |
| `src-tauri` | desktop app (Tauri) |
| `Dockerfile`, `compose.yml` | operation · `Dockerfile.dev`, `Dockerfile.windows`, `compose.dev.yml` development and Windows build |
| `scripts/` | `build-windows.sh`, `fetch-ffmpeg.sh`, `rust-licenses.py`, `collect-sources.sh` |

The change history is in [CHANGELOG.md](CHANGELOG.md), notes for further development (in German) in [CLAUDE.md](CLAUDE.md).

## Known limitations

- HE-AAC is not supported (would need `libfdk_aac`).
- The online lookup does not provide the total number of books in a series (“of X”); enter it by hand.
- Chapters stay unchanged when files are added, removed or reordered; create them again with “Generate chapters”.
- Windows: the installer is unsigned and untested; sorting the file list by dragging may fail there (↑/↓ always works).

## License

[MIT](LICENSE). The packages contain third-party software under its own licenses (among others FFmpeg: LGPL in the Windows installer, GPL in the Docker image),
see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The online lookup uses unofficial interfaces; use at your own risk.
