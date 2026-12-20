# Audiobook Creator – Projektnotizen für Claude

M4B-Hörbücher erstellen: Kapitel (nach Quelldateien, CUE/Text, aus vorhandener M4B, Audnexus-Abgleich), Cover, Tags
(Titel, Autor, Erzähler, Serie/Band, ASIN), AAC / Opus / Kopieren mit einstellbarer Bitrate. Läuft als **Desktop-App (Tauri)** und als **Docker-Webserver**.

Veröffentlicht: https://github.com/dockercraft-yt/Audiobook-Creator (MIT), Releases mit AppImage, deb, rpm und Windows-Installer, Image `ghcr.io/dockercraft-yt/audiobook-creator`.

**Sprache:** Chat und `CLAUDE.md` auf Deutsch, alles andere im Repo auf Englisch (Code-Kommentare, Meldungen, Skripte, Workflow, Doku; deutsche Fassung nur `README.de.md`).
Die Oberfläche ist zweisprachig EN/DE: Wörterbuch `L`/`t()` in `index.html`; Fehlermeldungen aus Rust sind englisch und werden über `DE_ERRORS` übersetzt. **Neue Texte immer in beiden Sprachen.**

Zusätzlich gelten die globalen Regeln des Nutzers (außerhalb des Repos).

## Offene Punkte

- **Windows:** Der Installer lief noch nie auf einem echten Windows. Prüfen: Installation, Start, Dateiauswahl, Encode, Abbruch, Logdatei (`%LOCALAPPDATA%\io.github.audiobook-creator\logs`),
  kein Konsolenfenster beim Start von ffmpeg/ffprobe (`crates/core/src/lib.rs::command`). Er ist unsigniert (SmartScreen-Warnung), die WebView2-Laufzeit lädt er bei Bedarf nach.
- **Drag & Drop auf Windows:** Mit `dragDropEnabled` (Tauri-Standard) fängt Tauri das Ziehen ab, das HTML5-Sortieren der Dateiliste kann dort versagen (↑/↓ geht immer).
  Falls nötig: Sortierung ohne HTML5-DnD (Maus-Ereignisse) umbauen.
- **Kapitel bei geänderten Dateien:** bewusst vertagt. Sie bleiben unverändert, wenn Dateien hinzukommen, entfallen oder umsortiert werden.
  Kein automatisches Neuerzeugen mit Rückfrage einbauen (der Nutzer mochte die Abfrage nicht).

## Erledigt / Werkzeugnotizen

- **Screenshots (2026-12-20):** `docs/screenshots/` (Titelbild `main-split[-de].png` = Hauptfenster hell/dunkel diagonal geteilt, Server-Dialog EN/DE) sind in `README.md` und `README.de.md` eingebunden.
  Das Titelbild entsteht aus je einer hellen und dunklen Aufnahme (`view.py en|de`, dunkel mit `DARK=1`, Suffix frei) per ImageMagick: Maske `polygon 0,0 1040,0 560,1147 0,1147` (weiß = hell), Linie `#e08a4f` 3 px; die Einzelaufnahmen liegen nicht im Repo.
  Neu aufnehmen, falls sich die Oberfläche ändert: Skripte in `dist/screenshots/scripts/` (`Dockerfile`, `gen.sh` = Beispiel-MP3s, `cover.svg`, `view.py <en|de> <Suffix>`; dunkel mit Umgebungsvariable `DARK=1`,
  `GTK_THEME` wirkt in WebKit nicht). Server: das veröffentlichte Image mit `ABC_AUTH=off` und den Beispieldaten unter `/data`; Aufnahme-Container mit `--network container:<Server>` **und `--init`**,
  `GDK_SCALE=2`, Xvfb 2400x1720, `-v …:/out`, `-v …/scripts:/s`; Bilder danach mit ImageMagick auf 128 Farben verkleinern (je ~100 KB). In zsh Umgebungsvariablen nicht per `${x:+-e A=1}` zusammensetzen (kein Word-Splitting).
- **Geprüft am 2026-12-20 (Linux, Xvfb):** Online-Dialog (Docker-UI, EN/DE, Strg+F, Suche, Anwenden mit Metadaten/Cover/Kapiteln) und Desktop-App (Dateien-/Ordner-Dialog, „Speichern unter …“ mit echter Auswahl, Kapitel aus Dateien, Encode, Abbruch mit Rückfrage ohne Restdatei, Logfile).
  Tricks: GTK-Ordnerdialog steht ohne gvfs in „Recent“ → erst „Home“ anklicken, dann Strg+L + Pfad + Enter. Dev-Volumes (`cargo-cache`, `target-cache`) einmalig mit `--user root … chown -R 1000:1000 /cargo /work/target` freigeben.
  Das Aufnahme-Image braucht `glib-networking` + `ca-certificates`, sonst laden Vorschaubilder (HTTPS) nicht. Offen bleibt nur das echte Windows.

## Entschieden (Nutzer)

- **HE-AAC** entfällt (braucht `libfdk_aac`). Die Serien-Gesamtzahl („von X“) liefert der Online-Abgleich nicht, sie wird von Hand eingetragen.
- **macOS** bleibt außen vor.
- **Image-Größe** bleibt bei rund 219 MB (Alpine mit `apk add ffmpeg`); kein eigener Minimal-FFmpeg-Build.
- `.env.example` bleibt mit `ABC_AUTH=off` und `ABC_PASSWORD=CHANGEME` wie sie ist. Die README weist darauf hin, dass man für den Login `ABC_AUTH=on` setzen muss.
- Kein Upload im Browser: Die Hörbücher liegen im Docker-Betrieb schon in `./data`.
- Die README sagt in beiden Sprachen, dass die Software vollständig mit KI geschrieben wurde.

## Git und Release

- Gearbeitet wird auf `dev`. **Push ist nach außen sichtbar → vorher bestätigen lassen.** Autor im Repo ist die GitHub-Noreply-Adresse; keine persönlichen Namen oder Pfade einchecken. `gh` ist nicht installiert.
- Neue Version: auf `dev` `VERSION`, die drei `Cargo.toml`, `src-tauri/tauri.conf.json` und den Abschnitt in `CHANGELOG.md` ändern, Pull Request nach `main` (Probelauf), **der Nutzer merged selbst**.
  `.github/workflows/release.yml` veröffentlicht nur, wenn sich `VERSION` auf `main` ändert und der Tag noch nicht existiert.
- Der FFmpeg-Pin in `scripts/fetch-ffmpeg.sh` muss ein **Monatsend-Build** von BtbN sein (Tagesstände werden dort nach einiger Zeit gelöscht).
- **Lizenzen:** Windows-Installer mit LGPL-FFmpeg (als eigenes Programm, austauschbar), Docker-Image mit GPL-FFmpeg. Deshalb hängen am Release die Quelltexte
  (`scripts/collect-sources.sh`) und Lizenzlisten (`scripts/rust-licenses.py`); sie müssen bleiben, solange Image und Installer verfügbar sind. Siehe `THIRD-PARTY-NOTICES.md`.
- Die GitHub-Runner werden von `gitlab.alpinelinux.org` abgewiesen → `aports` kommt vom GitHub-Spiegel. Git Bash auf den Windows-Runnern hat kein `unzip` → `7z`.

## Doku pflegen

Bei jeder nennenswerten Änderung `CHANGELOG.md` (Abschnitt `[Unreleased]`) und, wenn sich Verhalten oder Bedienung ändern, `README.md` **und** `README.de.md` mitziehen.

## Architektur

| Teil | Pfad | Inhalt |
|---|---|---|
| Kern | `crates/core` | `probe` (ffprobe), `chapters` (Dateien/CUE/Text/ffmetadata), `encode` (FFmpeg-Aufruf, Fortschritt, Abbruch, Zusatz-Tags via `mp4ameta`), `online` (Audible-Suche + Audnexus), `model` |
| Logik | `crates/server/src/api.rs` | Ein Verteiler `Api::call(befehl, args)`: `browse, probe, chapters_files, chapters_import, cover_data, online_search, online_book, online_cover, encode, job, cancel` |
| HTTP | `crates/server/src/lib.rs`, `auth.rs`, `main.rs` | `POST /api/<befehl>` (JSON-Pflicht), Anmeldeseite mit Sitzungs-Cookie (`web/login.html`), Logging (`init_logging`) |
| UI | `crates/server/web/index.html` | **Eine Datei**, Vanilla HTML/CSS/JS, für Desktop und Docker identisch. `call(cmd,args)` ist die einzige Brücke (Tauri `invoke('api')` bzw. `fetch('/api/…')`). `window.__TAURI__` entscheidet: Desktop = native Dialoge + Drag&Drop über `onDragDropEvent`, Docker = die Knöpfe öffnen den Auswahl-Dialog für Server-Dateien (`<dialog id="srv">`) |
| Desktop | `src-tauri` | Kein Server, kein Port. Befehl `api` ruft denselben Verteiler auf; Plugin `dialog`; Berechtigungen in `capabilities/default.json`; FFmpeg-Sidecar nur unter Windows (`tauri.windows.conf.json`) |
| UI-Vorgabe | `docs/ui/LAYOUT-SPEC.md`, `docs/ui/layout-mockup.html` | Spezifikation der Oberfläche und Klick-Prototyp (nur Referenz, Demo-Daten) |
| Logo | `assets/logo.svg` | Vorlage für alles: `src-tauri/app-icon.png` → `cargo tauri icon`; zusätzlich inline in `index.html`/`login.html` (Kopfzeile, Favicon) |

Wichtige technische Entscheidungen / Fallstricke:
- **Tags:** FFmpeg schreibt Cover nur ohne `+use_metadata_tags`. Darum schreibt FFmpeg die Standard-Tags (+ `show`, `grouping`, `track`) und danach
  `write_extra_tags()` (mp4ameta) die freien Tags `series`, `series-part`, `asin` sowie die Movement-Atome (©mvn/©mvi/©mvc/shwm). Ein Test prüft, dass das Audio dabei bitgenau bleibt.
- M4B-Marke `M4B ` nur mit dem `ipod`-Muxer (`-brand`); Opus braucht den `mp4`-Muxer (kein Apple Books).
- `index.html`: Der Server hängt `window.ABC_AUTH = true` per Textersetzung hinter das **erste** `<body>` – das Tag muss exakt `<body>` bleiben und genau einmal vorkommen.
  Theme läuft nur über `prefers-color-scheme` (keine Attribute am `<body>`).
- **Jobs und Anmeldung:** `Api::cancel_all()` wird beim Abmelden aufgerufen (nur mit gültiger Sitzung, `auth.rs`); ein zweiter Job auf dieselbe Ausgabedatei wird abgelehnt (`api.rs`).
  Die UI merkt sich den laufenden Job in `sessionStorage` (`abcJob`) und nimmt ihn nach dem Neuladen wieder auf (`resumeJob`). Jobs liegen nur im Speicher: ein Neustart des Containers beendet sie.
  **Container nie neu starten/neu bauen, solange ein Job läuft** (vorher `docker compose top` und das Log ansehen).
- Audnexus-Kapitel beginnen ~4,2 s später (Audible-Intro, `intro_ms`) – dafür gibt es „Intro abziehen“. Suchtreffer haben nur ganze Minuten (Laufzeit-Abgleich ±60 s).
- Secrets: **kein Infisical für dieses Projekt.** Der Nutzer pflegt `ABC_PASSWORD` selbst in `.env` (in `.gitignore`/`.dockerignore`). Den Wert nie ausgeben.

## Betrieb (Docker)

`docker compose up -d` → http://localhost:8080 (Port nur an `127.0.0.1`). `compose.yml` nutzt das fertige Image von GHCR; lokale Änderungen testen mit `build: .` statt `image:` (nicht so committen).
Container nur auf Wunsch starten oder neu starten (`docker compose pull && docker compose up -d`). Variablen: siehe `README.md`.

## Entwickeln – alles im Container (nichts auf dem Host installieren)

```
docker compose -f compose.dev.yml run --rm dev cargo test --workspace
docker compose -f compose.dev.yml run --rm dev cargo build --workspace      # VOR Praxistests mit target/debug/*: cargo test baut die Binärdateien nicht neu
docker build -t audiobook-creator .                                         # Produktiv-Image
# AppImage nach dist/ (beim ersten Mal tauri-cli ins Cargo-Volume installieren: cargo install tauri-cli --version "^2" --locked):
docker compose -f compose.dev.yml run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 dev sh -c \
  'cd src-tauri && /cargo/bin/cargo-tauri tauri build --bundles appimage && cp /work/target/release/bundle/appimage/*.AppImage /work/dist/'
./scripts/build-windows.sh                                                  # Windows-Installer (Cross-Build, nur NSIS) nach dist/
```
- Windows-Cross-Build: `Dockerfile.windows` (Debian **Trixie**, NSIS ≥ 3.09 nötig), `cargo-xwin` lädt das Microsoft-SDK in das Volume `xwin-cache`. FFmpeg liegt danach in `src-tauri/binaries/` (`.gitignore`, ~276 MB).
- Dev-Image (`Dockerfile.dev`) enthält Rust, Node, FFmpeg, Tauri-Abhängigkeiten, Xvfb, xdotool, ImageMagick 6 (`convert`), Python-GI + WebKit2 (nur Testwerkzeug).
- Tests: Kern (Kapitel-Parser, echte Encodes mit Cover/Tags/Mixed-Inputs/Opus/Copy, Audio-Hash mit/ohne Serien-Tags), Server (Login, Sitzung, Ablauf, Basic-Auth, `ABC_AUTH`), Online-Parser ohne Netz.
- **GUI-Tests ohne eigene Maus:** Xvfb + `import -window root` (Screenshots ansehen). Docker-UI: `server`-Binärdatei + kleines Python-WebKit-Fenster, per `run_javascript` skripten,
  Ergebnisse über `document.title` zurückmelden. Desktop-App: Binärdatei unter Xvfb starten, mit `xdotool` klicken (vor jedem Klick erst 10 px daneben bewegen).
  Jede Wartestelle mit Zeitgrenze versehen; Testskripte nicht ins Projekt legen.
- `/tmp` kann zwischen Sitzungen geleert sein: Testdateien vor `docker run -v` neu anlegen, sonst legt Docker einen root-Ordner an.
- Shell ist **zsh**: kein Word-Splitting bei `$VAR`, `rm *.png` bricht bei „no matches“ ab (`find … -delete`), `c` ist ein Alias.
- Testdaten: ein echtes Hörbuch in `data/` (nicht eingecheckt; Details in der Notiz-Datenbank `test-audiobook-folder`), nur lesend einbinden. Ausgabe nur nach `dist/test/`.
  Vor dem Löschen in `dist/` erst nachsehen, was dort liegt.
