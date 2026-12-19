#!/usr/bin/env bash
# Puts FFmpeg/FFprobe as Tauri sidecars into src-tauri/binaries (Windows/macOS only; on Linux the app uses the system FFmpeg).
# Usage: scripts/fetch-ffmpeg.sh <rust-target-triple>
set -euo pipefail
triple="${1:?target triple missing, e.g. x86_64-pc-windows-msvc}"
out="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/binaries"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
mkdir -p "$out"
case "$triple" in
  x86_64-pc-windows-msvc)
    # BtbN build, FFmpeg 9.1, LGPL (without GPL libraries such as x264/x265; contains libopus and the native AAC encoder).
    # Pinned to one release and verified against its checksums.sha256. Pin a month-end release: BtbN deletes the daily ones.
    tag="autobuild-2026-11-30-12-45"; zip="ffmpeg-n9.1-7-gb19b76de55-win64-lgpl-9.1.zip"
    base="https://github.com/BtbN/FFmpeg-Builds/releases/download/$tag"
    curl -fsSL -o "$tmp/ffmpeg.zip" "$base/$zip"
    curl -fsSL -o "$tmp/checksums.sha256" "$base/checksums.sha256"
    want="$(awk -v f="$zip" '$2 == f || $2 == "*" f {print $1}' "$tmp/checksums.sha256")"
    [ -n "$want" ] || { echo "No checksum found for $zip" >&2; exit 1; }
    echo "$want  $tmp/ffmpeg.zip" | sha256sum -c - >&2
    # Git Bash on the GitHub Windows runners has no unzip, but 7-Zip is installed there.
    # Relative names inside $tmp, so no path conversion is needed for the Windows program.
    (cd "$tmp"
     if command -v unzip >/dev/null; then unzip -q -j -o ffmpeg.zip '*/bin/ffmpeg.exe' '*/bin/ffprobe.exe' '*/LICENSE.txt'
     else 7z e -y -r ffmpeg.zip ffmpeg.exe ffprobe.exe LICENSE.txt >/dev/null; fi)
    cp "$tmp/ffmpeg.exe"  "$out/ffmpeg-$triple.exe"
    cp "$tmp/ffprobe.exe" "$out/ffprobe-$triple.exe"
    cp "$tmp/LICENSE.txt" "$out/FFMPEG-LICENSE.txt" ;;
  x86_64-apple-darwin|aarch64-apple-darwin)
    # UNTESTED and not pinned: evermeet.cx provides x86_64 builds (run on Apple Silicon through Rosetta).
    for t in ffmpeg ffprobe; do
      curl -fsSL -o "$tmp/$t.zip" "https://evermeet.cx/ffmpeg/getrelease/$t/zip"
      unzip -q -o "$tmp/$t.zip" -d "$tmp"; install -m755 "$tmp/$t" "$out/$t-$triple"
    done ;;
  *) echo "No sidecar needed or unknown target: $triple (Linux uses the system FFmpeg)" >&2; exit 1 ;;
esac
ls -la "$out"
