#!/usr/bin/env bash
# Builds the Windows installer (NSIS) by cross-building in a container (Dockerfile.windows, cargo-xwin).
# Result: dist/Audiobook Creator_<version>_x64-setup.exe
# The first run downloads the Microsoft Windows SDK/CRT (through cargo-xwin, license: XWIN_ACCEPT_LICENSE=1) and FFmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
C="docker compose -f compose.dev.yml"
mkdir -p dist
$C build windows
# New Docker volumes belong to root; the build environment runs as a normal user.
$C run --rm -u root windows sh -c '[ "$(stat -c %u /xwin)" = "1000" ] || chown -R 1000:1000 /xwin /cargo /work/target'
$C run --rm windows sh -c 'export PATH=/cargo/bin:$PATH
  command -v cargo-xwin  >/dev/null || cargo install --locked cargo-xwin
  command -v cargo-tauri >/dev/null || cargo install --locked tauri-cli --version "^2"'
[ -f src-tauri/binaries/ffmpeg-x86_64-pc-windows-msvc.exe ] || $C run --rm windows scripts/fetch-ffmpeg.sh x86_64-pc-windows-msvc
$C run --rm -e XWIN_ACCEPT_LICENSE=1 windows sh -c 'export PATH=/cargo/bin:$PATH
  cd src-tauri && cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
  cp /work/target/x86_64-pc-windows-msvc/release/bundle/nsis/*-setup.exe /work/dist/'
ls -la dist/*-setup.exe
