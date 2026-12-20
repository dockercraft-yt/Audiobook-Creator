# Audiobook Creator

![Audiobook Creator](assets/banner.svg)

[English](README.md) · **Deutsch**

> 🤖 **Diese Software wurde vollständig mit KI geschrieben** (Claude Code von Anthropic) – Code, Oberfläche und Dokumentation. Nutzung auf eigene Verantwortung.

Erstellt **M4B-Hörbücher** aus einzelnen Audiodateien: mit Kapiteln, Cover und sauberen Tags (Titel, Autor, Erzähler, Serie/Band, ASIN),
effizient kodiert mit einstellbarem Codec und einstellbarer Bitrate. Läuft als **Desktop-App** (Linux, Windows) und als **Docker-Webserver**.

Dieselbe Oberfläche und dieselbe Programmlogik stehen hinter beiden Varianten; Desktop und Docker unterscheiden sich nur darin, wie Dateien ausgewählt werden.
Die Oberfläche gibt es auf **Deutsch und Englisch** (folgt der Browser- bzw. Systemsprache, in der Kopfzeile umschaltbar).

![Hauptfenster hell und dunkel: Quelldateien, Buchdaten, Kapitel und Kodierung, gezeigt am Beispielbuch „The Fog Tower“](docs/screenshots/main-split-de.png)

## Funktionen

- **Quellen:** mehrere Dateien oder ganze Ordner (MP3, M4A, M4B, AAC, FLAC, OGG, Opus, WAV, WMA), natürlich sortiert („2“ vor „10“), Reihenfolge per Ziehen oder ↑/↓ änderbar.
  Gemischte Formate (Samplerate, Kanäle) werden beim Kodieren automatisch angeglichen.
- **Kapitel:**
  - nach Quelldateien (Titel aus den Datei-Tags oder dem Dateinamen),
  - aus Text („00:12:30 Kapitel 1“) oder CUE-Sheet, aus .cue/.txt-Dateien,
  - aus den vorhandenen Kapiteln einer M4B,
  - per **Online-Abgleich** (Audible-Katalog + Audnexus) mit Namen und Zeiten, optional ohne das ca. 4 s lange Audible-Intro.
  Kapitel sind frei editierbar (Startzeit, Titel, hinzufügen, löschen); die Oberfläche warnt sofort, wenn ein Kapitel hinter dem Ende liegt oder das erste nicht bei 0 beginnt.
- **Cover:** JPG oder PNG, eingebettet; auf Wunsch direkt vom Online-Abgleich.
- **Tags in der M4B:** Titel, Album, Autor, Albuminterpret, Erzähler (`composer`), Jahr, Genre (Standard „Audiobook“), Beschreibung, **Serie** (`series`, `series-part`, `show`, `grouping`,
  `track` „Band/Gesamt“, Movement-Atome für Apple-Player) und **ASIN** (`asin`).
- **Kodierung:** AAC-LC (echte M4B-Datei), Opus (im MP4-Container, spielt nicht in Apple Books) oder **Kopieren** ohne Neukodierung (gleiche Quellformate vorausgesetzt).
  Bitrate 32–192 kbps, Mono/Stereo und Samplerate einstellbar, geschätzte Dateigröße, Fortschritt mit Restzeit, Abbrechen mit Rückfrage.
- **Online-Abgleich:** Suche nach Titel, Autor oder ASIN in den Regionen de, us, uk, fr, it, es, ca, au, jp, in. Die Audnexus-Schnittstelle ist inoffiziell und kann sich ändern.

## Schnellstart

### Docker
```
cp .env.example .env        # Zugang eintragen und für den Login ABC_AUTH=on setzen (siehe unten)
mkdir -p data               # hier liegen Quell- und Zieldateien
docker compose up -d
```
Dann http://localhost:8080 öffnen. `compose.yml` nutzt das fertige Image `ghcr.io/dockercraft-yt/audiobook-creator:latest` (nur x86_64, ca. 220 MB).
Aktualisieren: `docker compose pull && docker compose up -d`.

Wer das Image selbst bauen will, ersetzt in `compose.yml` die Zeile `image:` durch `build: .` und startet mit `docker compose up -d --build`.

### Desktop
- **Linux:** AppImage, deb oder rpm aus den Releases (oder selbst gebaut, siehe „Builds“). FFmpeg muss auf dem System installiert sein.
- **Windows:** Installer aus den Releases (oder selbst gebaut); FFmpeg ist enthalten. Der Installer ist nicht signiert (SmartScreen warnt) und wurde noch nicht auf einem echten Windows geprüft.
- **macOS:** nicht verfügbar.

## Docker (Betrieb)

**Dateien:** Lege die Hörbücher in den Ordner `./data` (im Container `/data`). Im Browser öffnen „Dateien …“, „Ordner …“, das leere Cover und „Kapitel-Datei öffnen …“ einen
Auswahl-Dialog für Server-Dateien: Brotkrumen-Navigation, Mehrfachauswahl mit Häkchen (auch über mehrere Ordner), „Alle Audiodateien in diesem Ordner“, bereits hinzugefügte Dateien sind
als „im Projekt“ markiert. Nach „Hinzufügen“ ist die Dateiliste sofort aktuell. Ein Upload vom eigenen Rechner gibt es nicht.

**Anmeldung:** Beim Öffnen erscheint eine Anmeldeseite (Benutzer und Passwort). Danach gilt eine Sitzung für eine feste Zeit
und läuft dann ab; mit „Abmelden“ (oben rechts) beendest du sie sofort.

| | Standard | Einstellen in `.env` |
|---|---|---|
| Login an/aus | `on` | `ABC_AUTH` (`off` schaltet den Login komplett aus, ein gesetztes Passwort wird dann ignoriert) |
| Benutzer | `admin` | `ABC_USER` |
| Passwort | – (leer = **kein Schutz**) | `ABC_PASSWORD` (oder `ABC_PASSWORD_FILE` mit einem Docker-Secret) |
| Sitzungsdauer | 12 Stunden ab der Anmeldung | `ABC_SESSION_HOURS` |

- Benutzername und Passwort müssen beide stimmen (Groß-/Kleinschreibung zählt). Falsche Eingaben werden verzögert.
- **Abmelden bricht eine laufende Konvertierung ab** (die Oberfläche fragt vorher nach). Lädt man die Seite während einer Konvertierung neu, zeigt die Fußleiste wieder Fortschritt und „Abbrechen“.
  Ein zweiter Auftrag auf dieselbe Ausgabedatei wird abgelehnt.
- Sitzungen und laufende Aufträge liegen im Speicher: Ein Neustart des Containers beendet beides. **Den Container nicht neu starten, solange konvertiert wird.**
- Hinter einem HTTPS-Reverse-Proxy (Header `X-Forwarded-Proto: https`) wird das Cookie zusätzlich als `Secure` gesetzt.
- Skripte können Basic Auth nutzen: `curl -u admin:PASSWORT -H 'Content-Type: application/json' -d '{}' http://localhost:8080/api/browse`.
- Mit `ABC_AUTH=off` oder ohne Passwort ist die Oberfläche ungeschützt; der Port ist deshalb standardmäßig nur lokal (`127.0.0.1:8080`) erreichbar.
  **Die Vorlage `.env.example` liefert bewusst `ABC_AUTH=off`:** Wer sie kopiert, hat zunächst keinen Login. Für die Anmeldung `ABC_AUTH=on` setzen und ein Passwort eintragen
  (der Standard des Servers ohne diese Variable ist `on`).

## Desktop-App

Die Desktop-App (Tauri) hat **keinen Server und keinen Netzwerk-Port**: Die Oberfläche ruft die Programmlogik direkt über den Tauri-Befehl `api` auf.
Dateien wählst du über die nativen Dialoge des Betriebssystems; Dateien, Ordner, Bilder und Kapiteldateien lassen sich auch ins Fenster ziehen.

- **Logdatei:** Linux `~/.local/share/io.github.audiobook-creator/logs/`, Windows `%LOCALAPPDATA%\io.github.audiobook-creator\logs`. Pegel über `ABC_LOG`.
- **FFmpeg:** Unter Windows liegen `ffmpeg` und `ffprobe` neben der Programmdatei. Unter Linux nutzt die App das FFmpeg des Systems (deb/rpm-Paket hängen davon ab).

## Oberfläche

In der Docker-Variante öffnen die Knöpfe einen Dialog zur Auswahl von Dateien auf dem Server:

![Dialog zur Auswahl von Audiodateien auf dem Server](docs/screenshots/file-picker-de.png)

Kopfzeile mit Titel und Gesamtdauer · links die **Quelldateien** · rechts **Buch** (Cover und Metadaten) und **Kapitel** · unten **Kodierung und Ausgabe** mit dem Knopf „Hörbuch erstellen“.
Während des Kodierens ersetzt eine Fortschrittszeile die Fußleiste; Fehler, „Fertig“ und „Abgebrochen“ erscheinen dort als Zeile. Hell und Dunkel folgen dem System.

Tastenkürzel: **Strg+O** Dateien hinzufügen · **Strg+F** Online-Abgleich · **Strg+Enter** Hörbuch erstellen · **Esc** schließt Menü und Dialoge.

Die Vorgabe der Oberfläche steht in [docs/ui/LAYOUT-SPEC.md](docs/ui/LAYOUT-SPEC.md), der Klick-Prototyp dazu in [docs/ui/layout-mockup.html](docs/ui/layout-mockup.html).

## Umgebungsvariablen

| Variable | Bedeutung |
|---|---|
| `ABC_BIND` | Adresse des Servers (Standard lokal `127.0.0.1:8080`, im Docker-Image `0.0.0.0:8080`) |
| `ABC_ROOT` | beschränkt den Dateizugriff des Servers auf einen Ordner (im Docker-Image `/data`) |
| `ABC_AUTH` | `on` (Standard) oder `off` – Anmeldung ein-/ausschalten |
| `ABC_USER` | Benutzername (Standard `admin`) |
| `ABC_PASSWORD` / `ABC_PASSWORD_FILE` | Passwort bzw. Datei mit dem Passwort (Docker-Secret); leer = kein Schutz |
| `ABC_SESSION_HOURS` | Gültigkeit einer Anmeldung in Stunden (Standard 12) |
| `ABC_LOG`, `ABC_LOG_FILE` | Log-Pegel (`info`, `debug`, …) bzw. zusätzliche Logdatei des Servers |
| `ABC_FFMPEG`, `ABC_FFPROBE` | Pfade zu `ffmpeg`/`ffprobe`, falls sie nicht im Suchpfad liegen |

## Entwicklung (alles im Container)

Auf dem Rechner wird nichts installiert, alles läuft in Docker (`compose.dev.yml`):
```
docker compose -f compose.dev.yml run --rm dev cargo test --workspace
docker compose -f compose.dev.yml run --rm dev cargo build --workspace       # vor Praxistests mit target/debug/*
docker compose -f compose.dev.yml run --rm dev cargo run -p audiobook_server  # ABC_BIND=0.0.0.0:8080 für Zugriff vom Host
```
Die Tests prüfen u. a. echte Encodes (Cover, Tags, gemischte Quellen, Opus, Kopieren), dass das Audio durch die Zusatz-Tags unverändert bleibt, sowie Anmeldung, Sitzungsablauf und das Abbrechen beim Abmelden.

### Builds
```
docker build -t audiobook-creator .                         # Docker-Image
# Linux-AppImage nach dist/:
docker compose -f compose.dev.yml run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 dev sh -c \
  'cd src-tauri && /cargo/bin/cargo-tauri tauri build --bundles appimage && cp /work/target/release/bundle/appimage/*.AppImage /work/dist/'
./scripts/build-windows.sh                 # Windows-Installer (Cross-Build im Container) nach dist/
```
Der Windows-Build (`Dockerfile.windows`, `cargo-xwin`, NSIS) lädt beim ersten Lauf das Microsoft-Windows-SDK und ein auf FFmpeg 9.1 gepinntes, per Prüfsumme geprüftes LGPL-FFmpeg
(`scripts/fetch-ffmpeg.sh <Target>`, landet in `src-tauri/binaries/`).

### Release
Der Workflow `.github/workflows/release.yml` veröffentlicht, wenn sich `VERSION` auf `main` ändert: AppImage, deb, rpm, Windows-Installer (GitHub-Release) und das Docker-Image (GHCR),
dazu die Lizenzhinweise und Quelltexte der GPL-Bestandteile. Ein Pull Request nach `main` baut alles zur Probe, ohne zu veröffentlichen.
Für eine neue Version `VERSION`, die drei `Cargo.toml`, `src-tauri/tauri.conf.json` und den Abschnitt in `CHANGELOG.md` gemeinsam anpassen.

### Projektstruktur
| Pfad | Inhalt |
|---|---|
| `crates/core` | FFmpeg-Kern: Einlesen, Kapitel, Kodierung, Zusatz-Tags, Online-Abgleich |
| `crates/server` | gemeinsame Programmlogik (`api.rs`), HTTP-Server mit Anmeldung, die Weboberfläche `web/index.html` (eine Datei, ohne Build-Schritt) |
| `src-tauri` | Desktop-App (Tauri) |
| `Dockerfile`, `compose.yml` | Betrieb · `Dockerfile.dev`, `Dockerfile.windows`, `compose.dev.yml` Entwicklung und Windows-Build |
| `scripts/` | `build-windows.sh`, `fetch-ffmpeg.sh`, `rust-licenses.py`, `collect-sources.sh` |

Weitere Notizen für die Weiterentwicklung stehen in [CLAUDE.md](CLAUDE.md), die Änderungshistorie in [CHANGELOG.md](CHANGELOG.md).

## Lizenz

[MIT](LICENSE). Die Pakete enthalten Software Dritter unter eigenen Lizenzen (u. a. FFmpeg: LGPL im Windows-Installer, GPL im Docker-Image),
siehe [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Der Online-Abgleich nutzt inoffizielle Schnittstellen, Nutzung auf eigene Verantwortung.

## Bekannte Einschränkungen

- HE-AAC wird nicht unterstützt (bräuchte `libfdk_aac`).
- Die Gesamtzahl einer Serie („von X“) liefert der Online-Abgleich nicht, sie wird von Hand eingetragen.
- Kapitel bleiben unverändert, wenn Dateien hinzukommen, wegfallen oder umsortiert werden; sie lassen sich über „Kapitel erzeugen“ neu anlegen.
- Windows: Der Installer ist unsigniert und ungetestet; das Sortieren der Dateiliste per Ziehen kann dort versagen (↑/↓ geht immer).
