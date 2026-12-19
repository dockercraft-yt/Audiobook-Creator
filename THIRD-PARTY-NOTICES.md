# Third-party notices

Audiobook Creator itself is licensed under the MIT license (`LICENSE`). The distributed packages also contain
software by others under their own licenses. These licenses are not replaced by the MIT license.

## FFmpeg

The application runs `ffmpeg` and `ffprobe` as separate programs; it does not link against them.

| Package | FFmpeg build | License | Source |
|---|---|---|---|
| Windows installer | [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds), pinned in `scripts/fetch-ffmpeg.sh` | LGPL-3.0 | attached to the GitHub release (FFmpeg source and BtbN build scripts, which fetch the bundled libraries) |
| Docker image | Alpine Linux package `ffmpeg` | GPL (built with `--enable-gpl --enable-version3`) | `docker-image-sources.tar` in the GitHub release |
| Linux AppImage, deb, rpm | not included, the system FFmpeg is used | – | – |

The Windows installer places `ffmpeg.exe` and `ffprobe.exe` next to the application, so you can replace them with your own build.
The license text is installed as `FFMPEG-LICENSE.txt`. FFmpeg is a trademark of Fabrice Bellard: <https://ffmpeg.org>.

## Docker image

The image is based on Alpine Linux. It contains further packages under GPL, LGPL, MPL, MIT, BSD and other licenses
(for example BusyBox, GPL-2.0-only). Each release contains

- `docker-image-packages.tsv` – all packages with version, license, origin and Alpine build recipe commit,
- `docker-image-sources.tar` – build recipes and source archives of the GPL, LGPL and MPL packages.

## Linux AppImage

The AppImage bundles system libraries of the build system (Ubuntu), among them GTK and WebKitGTK (mainly LGPL).
Their source is available from the Ubuntu archive: <https://packages.ubuntu.com>.

## Rust libraries

The license texts of all Rust libraries built into the programs are in `THIRD-PARTY-RUST.txt`
(included in the Docker image and the installers, and attached to each release).

## Online services

Online lookup uses the unofficial Audible catalog interface and [Audnexus](https://audnex.us). Use it at your own risk;
these interfaces can change or be withdrawn at any time. Covers and metadata belong to their respective rights holders.
This project is not affiliated with Audible or Amazon.
