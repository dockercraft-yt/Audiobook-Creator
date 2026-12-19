#!/usr/bin/env bash
# Legt FFmpeg/FFprobe als Tauri-Sidecars nach src-tauri/binaries (nur Windows/macOS; unter Linux nutzt die App das System-FFmpeg).
# Aufruf: scripts/fetch-ffmpeg.sh <rust-target-triple>
set -euo pipefail
triple="${1:?Target-Triple fehlt, z. B. x86_64-pc-windows-msvc}"
out="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/binaries"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
mkdir -p "$out"
case "$triple" in
  x86_64-pc-windows-msvc)
    # BtbN-Build, FFmpeg 9.1, LGPL (ohne GPL-Bibliotheken wie x264/x265; enthält libopus und den nativen AAC-Encoder).
    # Fest auf einen Release gepinnt und gegen dessen checksums.sha256 geprüft.
    tag="autobuild-2026-12-18-12-47"; zip="ffmpeg-n9.1-55-g7b14643730-win64-lgpl-9.1.zip"
    base="https://github.com/BtbN/FFmpeg-Builds/releases/download/$tag"
    curl -fsSL -o "$tmp/ffmpeg.zip" "$base/$zip"
    curl -fsSL -o "$tmp/checksums.sha256" "$base/checksums.sha256"
    want="$(awk -v f="$zip" '$2 == f || $2 == "*" f {print $1}' "$tmp/checksums.sha256")"
    [ -n "$want" ] || { echo "Keine Prüfsumme für $zip gefunden" >&2; exit 1; }
    echo "$want  $tmp/ffmpeg.zip" | sha256sum -c - >&2
    unzip -q -j "$tmp/ffmpeg.zip" '*/bin/ffmpeg.exe' '*/bin/ffprobe.exe' -d "$tmp"
    cp "$tmp/ffmpeg.exe"  "$out/ffmpeg-$triple.exe"
    cp "$tmp/ffprobe.exe" "$out/ffprobe-$triple.exe" ;;
  x86_64-apple-darwin|aarch64-apple-darwin)
    # UNGETESTET und nicht gepinnt: evermeet.cx liefert x86_64-Builds (auf Apple Silicon über Rosetta lauffähig).
    for t in ffmpeg ffprobe; do
      curl -fsSL -o "$tmp/$t.zip" "https://evermeet.cx/ffmpeg/getrelease/$t/zip"
      unzip -q -o "$tmp/$t.zip" -d "$tmp"; install -m755 "$tmp/$t" "$out/$t-$triple"
    done ;;
  *) echo "Kein Sidecar nötig/unbekannt für Target: $triple (Linux nutzt das System-FFmpeg)" >&2; exit 1 ;;
esac
ls -la "$out"
