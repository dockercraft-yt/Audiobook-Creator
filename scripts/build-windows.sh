#!/usr/bin/env bash
# Baut den Windows-Installer (NSIS) per Cross-Build im Container (Dockerfile.windows, cargo-xwin).
# Ergebnis: dist/Audiobook Creator_<Version>_x64-setup.exe
# Beim ersten Lauf werden das Microsoft-Windows-SDK/CRT (über cargo-xwin, Lizenz: XWIN_ACCEPT_LICENSE=1) und FFmpeg geladen.
set -euo pipefail
cd "$(dirname "$0")/.."
C="docker compose -f compose.dev.yml"
mkdir -p dist
$C build windows
# Neue Docker-Volumes gehören root; die Build-Umgebung läuft als normaler Benutzer.
$C run --rm -u root windows sh -c '[ "$(stat -c %u /xwin)" = "1000" ] || chown -R 1000:1000 /xwin /cargo /work/target'
$C run --rm windows sh -c 'export PATH=/cargo/bin:$PATH
  command -v cargo-xwin  >/dev/null || cargo install --locked cargo-xwin
  command -v cargo-tauri >/dev/null || cargo install --locked tauri-cli --version "^2"'
[ -f src-tauri/binaries/ffmpeg-x86_64-pc-windows-msvc.exe ] || $C run --rm windows scripts/fetch-ffmpeg.sh x86_64-pc-windows-msvc
$C run --rm -e XWIN_ACCEPT_LICENSE=1 windows sh -c 'export PATH=/cargo/bin:$PATH
  cd src-tauri && cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
  cp /work/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe /work/dist/'
ls -la dist/*-setup.exe
