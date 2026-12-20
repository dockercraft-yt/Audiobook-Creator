# Audiobook Creator – Projektnotizen für Claude

M4B-Hörbücher erstellen: Kapitel (nach Quelldateien, CUE/Text, aus vorhandener M4B, Audnexus-Abgleich), Cover, Tags
(Titel, Autor, Erzähler, Serie/Band, ASIN), AAC / Opus / Kopieren mit einstellbarer Bitrate. Läuft als **Desktop-App (Tauri)** und als **Docker-Webserver**.
Sprache: **Chat und `CLAUDE.md` auf Deutsch, alles andere im Repo auf Englisch** (Code-Kommentare, Meldungen, Skripte, Workflow, Doku; deutsche Fassung nur `README.de.md`). Die Oberfläche ist zweisprachig EN/DE (Wörterbuch `L`/`t()` in `index.html`, Fehlermeldungen aus Rust sind englisch und werden über `DE_ERRORS` übersetzt – neue Texte immer in beiden Sprachen). Zusätzlich gelten die globalen Regeln des Nutzers (außerhalb des Repos) (Docker-Tags/Uptime-Kuma erst beim Deployment auf den DockerServer).

## Als Nächstes (Reihenfolge)

**Stand 2026-12-19:** Erledigt sind Punkt 1 (Repo, Zweig `dev`), 2 (MIT, `THIRD-PARTY-NOTICES.md`), 3 (README EN + DE; `CHANGELOG.md` und `docs/ui/*` sind Englisch) und 5 (Oberfläche EN/DE).
Punkt 4 ist erledigt: **v0.1.0 ist seit dem 2026-12-20 veröffentlicht** (GitHub-Release und öffentliches Image `ghcr.io/dockercraft-yt/audiobook-creator`), ohne macOS (Nutzerentscheidung). Punkt 6 (Logo/Icon) ist erledigt: `assets/logo.svg` (Kopfhörer mit Buch, Vorlage für alles) → `src-tauri/app-icon.png` + `cargo tauri icon`; das Logo steckt zusätzlich inline in `index.html`/`login.html`.
Ablauf für die nächste Version: auf `dev` `VERSION`, die drei `Cargo.toml`, `tauri.conf.json` und den `CHANGELOG.md`-Abschnitt ändern, Pull Request nach `main` (Probelauf), der Nutzer merged selbst.
Der FFmpeg-Pin in `scripts/fetch-ffmpeg.sh` muss ein **Monatsend-Build** von BtbN sein (Tagesstände werden dort nach einiger Zeit gelöscht).

### Nächste Sitzung (vom Nutzer beschlossen, 2026-12-19)

Reihenfolge ist ein Vorschlag; Abhängigkeiten stehen dabei. Alle Punkte mit dem Nutzer abstimmen, bevor etwas veröffentlicht wird.

1. **Ins Repo bringen:** `https://github.com/dockercraft-yt/Audiobook-Creator`. Git-Repository ist angelegt, Arbeitszweig ist `dev` (setzt auf `origin/main` auf, dort lag nur die `LICENSE`); `main` kommt mit den Workflows. `gh` ist nicht installiert.
   - Vorher prüfen: `.gitignore` (muss `.env`, `data/`, `dist/`, `target/`, `src-tauri/binaries/*` (~276 MB Windows-FFmpeg), `src-tauri/gen/` ausschließen; `.dockerignore` ebenso) und dass keine Secrets im Verlauf landen
     (`.env` enthält das echte Passwort; `.env.example` mit `ABC_PASSWORD=CHANGEME` ist bewusst so). Das Repo auf GitHub kann schon Dateien enthalten (README/LICENSE) – erst `git fetch` ansehen, nichts überschreiben.
   - `git init`, Hauptzweig, erster Commit, Remote setzen, Push. **Push ist nach außen sichtbar → vorher bestätigen lassen; Zugangsdaten (SSH-Schlüssel/Token) legt der Nutzer an**, nichts davon in Dateien oder Logs ausgeben.
     Commit-Texte mit der in der Sitzung vorgegebenen Attribution beenden.
2. **MIT-Lizenz** (Nutzerfrage „sollte passen?“ – für den eigenen Code ja). Zu erledigen: `LICENSE` (Name des Rechteinhabers beim Nutzer erfragen), `license = "MIT"` in allen `Cargo.toml`, README-Hinweis, **Drittanbieter-Hinweise** (z. B. `THIRD-PARTY-NOTICES.md`).
   Dabei beachten (keine Rechtsberatung):
   - **Windows-Installer** enthält ein **LGPL-3.0-Build** von FFmpeg (BtbN, `--enable-version3`, ohne `--enable-gpl`): zulässig neben MIT-Code, wenn Lizenztext, Hinweis auf die Quelle
     (FFmpeg-Quellcode/BtbN-Release) und der Austausch möglich bleiben (liegt als eigenes Programm `ffmpeg.exe` neben der App – das erfüllt das).
   - **Docker-Image** enthält das Alpine-FFmpeg unter **GPL** (`--enable-gpl --enable-version3`, Paketlizenz `GPL-2.0-or-later AND LGPL-2.1-or-later`). Reine Dockerfile-Weitergabe ist unkritisch; wer das **fertige Image veröffentlicht** (z. B. GHCR),
     muss für das GPL-FFmpeg Quelltext-Angebot und Lizenzhinweis liefern. Alternativ ein LGPL-FFmpeg (eigener Minimal-Build, passt auch zum Wunsch nach einem kleineren Image).
   - Audible/Audnexus: inoffizielle Schnittstellen, Nutzung auf eigene Verantwortung (in README/Notices erwähnen); Cover/Metadaten gehören den Rechteinhabern.
3. **README auf Englisch und Deutsch, Englisch als Standard:** `README.md` = Englisch, `README.de.md` = Deutsch, gegenseitig verlinkt (Sprachumschalter oben). Inhalt der heutigen deutschen README übernehmen.
   Offen: `CHANGELOG.md` (heute Deutsch) ebenfalls zweisprachig oder auf Englisch umstellen? `docs/ui/*` und `CLAUDE.md` bleiben Deutsch (interne Doku), sofern der Nutzer nichts anderes sagt.
4. **Release-Workflow:** Neue Version veröffentlichen **nur, wenn sich `VERSION` ändert** (Auslöser z. B. `push` auf den Hauptzweig mit `paths: [VERSION]`, zusätzlich Prüfung, dass der Tag `v<VERSION>` noch nicht existiert).
   - Baut **alle Apps**: Linux (AppImage, ggf. deb/rpm), Windows (NSIS-Installer; lokal bereits per `scripts/build-windows.sh` gebaut, im Workflow nativ auf `windows-latest`), macOS (nie gebaut, FFmpeg-Sidecar ungepinnt/ungetestet),
     plus Docker-Image (GHCR, siehe Lizenzhinweis). Erzeugt ein GitHub-Release `v<VERSION>` mit den Dateien und den Release-Notes aus dem passenden `CHANGELOG.md`-Abschnitt.
   - Zuerst prüfen, dass `VERSION`, `Cargo.toml` und `src-tauri/tauri.conf.json` übereinstimmen (sonst abbrechen). Der bisherige Entwurf `.github/workflows/release.yml` (Auslöser `push` auf Tags `v*`/manuell) ist **nie gelaufen** und muss umgebaut werden.
   - Hängt von Punkt 1 ab. Sinnvoll erst nach Logo/Icon (Punkt 6), damit die Installer das echte Icon bekommen. Kein Code-Signing vorhanden (Windows SmartScreen warnt).
5. **Übersetzungen (Oberfläche):** Heute sind alle Texte deutsch fest eingebaut: `crates/server/web/index.html`, `login.html`, Fehlermeldungen in Rust (`api.rs`, `auth.rs`, Kern), Tauri-Dialogtexte, NSIS (Deutsch/Englisch bereits eingestellt).
   - Rahmen: bleibt **eine Datei** ohne Framework/Build-Schritt → kleines Wörterbuch mit `t('schlüssel')`, Sprache aus `navigator.language`, Umschalter + Merken (`localStorage`); Englisch als Rückfall.
   - Rust-Fehlermeldungen: entweder Fehlercodes plus Übersetzung in der Oberfläche oder Sprache pro Anfrage mitgeben – mit dem Nutzer entscheiden. Welche Sprachen außer Englisch/Deutsch? Zahlen-/Zeitformate prüfen (`44,1 kHz`).
   - Danach `docs/ui/LAYOUT-SPEC.md`, README und die GUI-Tests (suchen nach deutschen Texten!) anpassen.
6. **Logo und Icon-Design:** Das heutige Icon ist ein Platzhalter (`src-tauri/app-icon.png`, blaues Quadrat mit weißen Buchformen, per FFmpeg erzeugt). Zu liefern: Logo als **SVG**, App-Icon (1024 px, daraus `cargo tauri icon src-tauri/app-icon.png` für alle Größen inkl. `.ico`/`.icns`),
   Favicon für die Weboberfläche (gibt es noch nicht), Logo in der Kopfzeile, README-Banner/„Social Preview“ fürs GitHub-Repo. Stilwünsche des Nutzers erfragen (Farben passen zum Akzent Kupfer `#b4561f`, Hell/Dunkel beachten).

### Weitere offene Punkte (älter)

1. ~~Docker-Image schlank machen~~ **Erledigt (Alpine-Variante):** 770 MB → **219 MB**. Gewählt hat der Nutzer „Alpine mit apk-Paket“.
   - Aufbau (`Dockerfile`): Build-Stage `rust:1-alpine` (statisch gegen musl, die App ist 5 MB) → Laufzeit `alpine:3.25` + `apk add ffmpeg` (FFmpeg 9.1, Encoder `aac`/`libopus`,
     `ipod`/`mp4`-Muxer, Filter vorhanden). Läuft weiter als `USER 1000:1000`, `./data:/data` unverändert. `.dockerignore` schließt jetzt auch `dist/`, `docs/`, `.github/` aus
     (vorher ging `dist/` mit ~500 MB in jeden Build-Kontext). Das Compose-Build nutzt den klassischen Builder (kein BuildKit: keine `RUN --mount`-Caches verwenden).
   - Geprüft mit dem neuen Image: Login/Sitzung, Probe, AAC (gemischte Quellen, Cover, Kapitel, Tags inkl. `series`/`asin`), Opus, Kopieren, Pfadsperre, Online-Abfragen (TLS),
     und ein echtes Hörbuch (6 Dateien, 34 s für 86 min Audio, Decode ohne Fehler).
   - **Messwerte (falls es noch kleiner werden soll):** Das Alpine-FFmpeg-Paket macht ~211 MB aus (Hauptlast `libavcodec`, `libx265`, `libaom`, `libSvtAv1Enc` – Codecs, die wir nie nutzen).
     Das fertige Image `mwader/static-ffmpeg:9.1-1` ist **keine** Lösung (ffmpeg + ffprobe je 153 MB, Endergebnis ~315 MB) – wurde gemessen und verworfen.
     Der einzige Weg deutlich darunter ist ein **eigener minimaler FFmpeg-Build** (nur AAC/Opus, mp3/aac/flac/vorbis/opus/wav/wma-Decoder, `ipod`/`mp4`/`concat`/`ffmetadata`,
     Filter `aresample`/`aformat`/`concat`, Demuxer `image2`/PNG/JPEG für das Cover, ffprobe) – grob 20–40 MB Gesamtimage, Quellcode von ffmpeg.org mit Prüfsumme, erster Build 10–20 min.
     Tests ließen sich dagegen mit `ABC_FFMPEG`/`ABC_FFPROBE` auf die Minimal-Binärdateien richten (Testdaten erzeugt weiterhin das volle FFmpeg im Dev-Image).
2. ~~Docker: Dateiauswahl überarbeiten~~ **Erledigt:** Statt der Tabs „Projekt / Server-Dateien“ gibt es im Docker-/Browser-Modus jetzt dieselben Knöpfe wie am Desktop
   („Dateien …“, „Ordner …“, leeres Cover, „Kapitel-Datei öffnen …“, Drop-Zone), die einen **Auswahl-Dialog für Server-Dateien** öffnen (`<dialog id="srv">` in `index.html`,
   Spezifikation in `docs/ui/LAYOUT-SPEC.md` 2.2.1): vier Modi (Dateien/Ordner/Bild/Kapitel), Brotkrumen, Mehrfachauswahl über Ordner hinweg, „Alle Audiodateien“,
   „im Projekt“-Markierung, „Lese …“ im Dialog, Fehler bleiben im Dialog, Startordner = zuletzt besucht (Bild/Kapitel: Ordner der ersten Projektdatei).
   Nutzerwünsche, die das gelöst hat: kein Tab-Wechsel mehr, weniger Einzelklicks, Liste sofort aktuell. Die Hörbücher liegen im Docker-Betrieb schon in `./data` – ein **Upload ist nicht nötig**.
   Zusätzlich (beide Modi): Titelvorschlag aus dem Ordnernamen statt „01“, Ordnername in der Dateizeile bei doppelten Dateinamen (CD1/CD2).
   Noch denkbar (nicht gewünscht/entschieden): „Speichern unter …“ im Docker-Modus (heute wird der Ausgabepfad getippt), Dauer pro Datei im Dialog (bräuchte `probe` oder einen neuen Befehl).
3. **Windows-Installer:** Per Cross-Build im Container gebaut (`scripts/build-windows.sh`, ca. 90 s, Ergebnis `dist/Audiobook Creator_0.1.0_x64-setup.exe`, ~86 MiB, NSIS, deutsch/englisch).
   Geprüft: Installer enthält `audiobook_desktop.exe` (GUI-Programm), `ffmpeg.exe`, `ffprobe.exe` – alle drei **bitgleich** mit den Originalen. FFmpeg ist ein auf **9.1 gepinnter LGPL-Build von BtbN**
   (`scripts/fetch-ffmpeg.sh`, Prüfsumme gegen `checksums.sha256` des Release; enthält `libopus`, keine GPL-Bibliotheken). **Nie auf einem echten Windows gestartet** (hier gibt es keins) – vor Weitergabe
   auf Windows ausprobieren: Installation, Start, Dateiauswahl, Encode, Abbruch, Logdatei (`%LOCALAPPDATA%\io.github.audiobook-creator\logs`). Bekannte Risiken: Installer ist **unsigniert** (SmartScreen-Warnung),
   WebView2-Runtime wird bei Bedarf vom Installer nachgeladen (Internet nötig), HTML5-Sortieren der Dateiliste (siehe Punkt 4), das neue `CREATE_NO_WINDOW`-Flag (verhindert Konsolenfenster beim Start von ffmpeg/ffprobe,
   `crates/core/src/lib.rs::command`) ist nur kompiliert, nicht gelaufen. Nur NSIS wird gebaut (MSI geht nicht per Cross-Build).
   - Build-Umgebung: `Dockerfile.windows` (Debian **Trixie**: Tauris Installer braucht NSIS ≥ 3.09, Bookworm hat 3.08 und scheitert an `Win\RestartManager.nsh`), Compose-Dienst `windows` in `compose.dev.yml`,
     `cargo-xwin` lädt beim ersten Lauf das Microsoft-Windows-SDK/CRT in das Volume `xwin-cache` (`XWIN_ACCEPT_LICENSE=1` bestätigt die Microsoft-Lizenz). Neue Volumes gehören root – das Skript setzt die Rechte.
   - Der **GitHub-Workflow** `.github/workflows/release.yml` (echte Windows/macOS/Linux-Runner) ist weiterhin **nie gelaufen**; dafür fehlt ein Git-Repository und ein GitHub-Repo des Nutzers. **macOS** wurde nie gebaut
     (FFmpeg-Sidecar aus evermeet.cx, x86_64 per Rosetta, ungepinnt/ungetestet).
4. **Drag & Drop auf Windows:** Mit `dragDropEnabled` (Tauri-Standard) fängt Tauri das Ziehen ab, das HTML5-Sortieren der Dateiliste kann dort versagen.
   Auf Linux funktioniert beides (getestet). ↑/↓ funktioniert überall. Falls nötig: Sortierung ohne HTML5-DnD (Maus-Ereignisse) umbauen.
5. **Kapitel-Verhalten bei Änderung der Dateien** ist bewusst offen („entscheiden wir später“): Kapitel bleiben unverändert, wenn Dateien hinzukommen/entfallen/umsortiert werden.
   Kein automatisches Neuerzeugen mit Rückfrage einbauen (der Nutzer mochte die Abfrage nicht).
6. Kleinigkeiten: „Speichern unter …“ (nativer Dialog) wurde nicht mit echter Auswahl durchgeklickt, nur das Öffnen; das Projekt liegt seit dem 2026-12-19 in Git (Arbeitszweig `dev`).

Entschieden: **HE-AAC entfällt** (braucht `libfdk_aac`). Online-Abgleich liefert die Serien-Gesamtzahl nicht, „von X“ trägt der Nutzer selbst ein.

## Doku pflegen

Bei jeder nennenswerten Änderung `CHANGELOG.md` (Abschnitt `[Unreleased]`, auf Englisch) und, wenn sich Verhalten oder Bedienung ändern, `README.md` **und** `README.de.md` mitziehen (beide mit KI-Hinweis).
Die Version steht in `VERSION`, `Cargo.toml` (Workspace-Crates) und `src-tauri/tauri.conf.json` – bei einem Versionssprung alle drei gleichzeitig ändern.
Entschieden (Nutzer): `.env.example` bleibt mit `ABC_AUTH=off` und `ABC_PASSWORD=CHANGEME` wie sie ist – nicht ändern. Die README weist darauf hin, dass man für den Login `ABC_AUTH=on` setzen muss.

## Architektur

| Teil | Pfad | Inhalt |
|---|---|---|
| Kern | `crates/core` | `probe` (ffprobe), `chapters` (Dateien/CUE/Text/ffmetadata), `encode` (FFmpeg-Aufruf, Fortschritt, Abbruch, Zusatz-Tags via `mp4ameta`), `online` (Audible-Suche + Audnexus), `model` |
| Logik | `crates/server/src/api.rs` | Ein Verteiler `Api::call(befehl, args)`: `browse, probe, chapters_files, chapters_import, cover_data, online_search, online_book, online_cover, encode, job, cancel` |
| HTTP | `crates/server/src/lib.rs`, `auth.rs`, `main.rs` | `POST /api/<befehl>` (JSON-Pflicht), Anmeldeseite mit Sitzungs-Cookie (`web/login.html`), Logging (`init_logging`) |
| UI | `crates/server/web/index.html` | **Eine Datei**, Vanilla HTML/CSS/JS, für Desktop und Docker identisch. `call(cmd,args)` ist die einzige Brücke (Tauri `invoke('api')` bzw. `fetch('/api/…')`). `window.__TAURI__` entscheidet: Desktop = native Dialoge + Drag&Drop über `onDragDropEvent`, Docker = derselbe Aufbau, die Knöpfe öffnen den Auswahl-Dialog für Server-Dateien |
| Desktop | `src-tauri` | Kein Server, kein Port. Befehl `api` ruft denselben Verteiler auf; Plugin `dialog`; Berechtigungen in `capabilities/default.json`; FFmpeg-Sidecar nur für Windows/macOS (`tauri.windows.conf.json`, `tauri.macos.conf.json`) |
| UI-Vorgabe | `docs/ui/LAYOUT-SPEC.md`, `docs/ui/layout-mockup.html` | Spezifikation der Oberfläche (inkl. Abnahmeliste und Abweichungen der Umsetzung) und der Klick-Prototyp dazu (nur Referenz, Demo-Daten) |

Wichtige technische Entscheidungen / Fallstricke:
- **Tags:** FFmpeg schreibt Cover nur ohne `+use_metadata_tags`. Darum schreibt FFmpeg die Standard-Tags (+ `show`, `grouping`, `track`) und danach
  `write_extra_tags()` (mp4ameta) die freien Tags `series`, `series-part`, `asin` sowie die Movement-Atome (©mvn/©mvi/©mvc/shwm). Ein Test prüft, dass das Audio dabei bitgenau bleibt.
- M4B-Marke `M4B ` nur mit dem `ipod`-Muxer (`-brand`); Opus braucht den `mp4`-Muxer (kein Apple Books).
- `index.html`: Der Server hängt `window.ABC_AUTH = true` per Textersetzung hinter das **erste** `<body>` – das Tag muss exakt `<body>` bleiben und genau einmal vorkommen.
  Theme läuft nur über `prefers-color-scheme` (keine Attribute am `<body>`).
- **Jobs und Anmeldung:** `Api::cancel_all()` wird beim Abmelden aufgerufen (nur mit gültiger Sitzung, `auth.rs`); ein zweiter Job auf dieselbe Ausgabedatei wird abgelehnt (`api.rs`).
  Die UI merkt sich den laufenden Job in `sessionStorage` (`abcJob`) und nimmt ihn nach dem Neuladen wieder auf (`resumeJob`). Jobs liegen nur im Speicher: ein Neustart des Containers beendet sie.
  **Container nie neu starten/neu bauen, solange ein Job läuft** (vorher in `docker compose exec … ps` und im Log nachsehen).
- Audnexus-Kapitel beginnen ~4,2 s später (Audible-Intro, `intro_ms`) – dafür gibt es „Intro abziehen“. Suchtreffer haben nur ganze Minuten (Laufzeit-Abgleich ±60 s).
- Secrets: **kein Infisical für dieses Projekt.** Der Nutzer pflegt `ABC_PASSWORD` selbst in `.env` (Vorlage `.env.example`, beide in `.gitignore`/`.dockerignore`).
  Den Wert nie ausgeben.

## Betrieb (Docker)

`docker compose up -d` → http://localhost:8080 (Port nur an `127.0.0.1`). `compose.yml` nutzt das fertige Image von GHCR; lokale Änderungen testen mit `build: .` statt `image:` (nicht so committen). Variablen (siehe `.env.example`, `README.md`):
`ABC_AUTH` (`on`/`off`), `ABC_USER` (Standard `admin`), `ABC_PASSWORD` / `ABC_PASSWORD_FILE`, `ABC_SESSION_HOURS` (Standard 12), `ABC_ROOT` (Dateizugriff begrenzen),
`ABC_BIND`, `ABC_LOG`, `ABC_LOG_FILE`, `ABC_FFMPEG`, `ABC_FFPROBE`. Das laufende Container des Nutzers wird nur auf Wunsch neu gestartet (`docker compose pull && docker compose up -d`).

## Entwickeln – alles im Container (nichts auf dem Host installieren)

```
docker compose -f compose.dev.yml run --rm dev cargo test --workspace
docker compose -f compose.dev.yml run --rm dev cargo build --workspace      # VOR Praxistests mit target/debug/*: cargo test baut die Binärdateien nicht neu
docker build -t audiobook-creator .                                                           # Produktiv-Image
# AppImage nach dist/:
docker compose -f compose.dev.yml run --rm -e APPIMAGE_EXTRACT_AND_RUN=1 -e NO_STRIP=1 dev sh -c \
  'cd src-tauri && /cargo/bin/cargo-tauri tauri build --bundles appimage && cp /work/target/release/bundle/appimage/*.AppImage /work/dist/'
```
- Windows-Installer bauen: `./scripts/build-windows.sh` (siehe Punkt 3 unter „Als Nächstes“). Der große FFmpeg-Download steht dann in `src-tauri/binaries/` (in `.gitignore`, ~276 MB).
- Dev-Image (`Dockerfile.dev`) enthält Rust, Node, FFmpeg, Tauri-Abhängigkeiten, Xvfb, xdotool, ImageMagick, Python-GI + WebKit2 (nur Testwerkzeug). `tauri-cli` liegt im Cargo-Volume.
- Tests: Kern (Kapitel-Parser, echte Encodes mit Cover/Tags/Mixed-Inputs/Opus/Copy, Audio-Hash mit/ohne Serien-Tags), Server (Login, Sitzung, Ablauf, Basic-Auth, `ABC_AUTH`), Online-Parser ohne Netz.
- **GUI-Tests ohne eigene Maus:** Xvfb + `xdotool` + `import -window root` (Screenshots ansehen). Desktop-App: Xvfb, Binärdatei starten, mit `xdotool` klicken
  (vor jedem Klick erst 10 px daneben bewegen, sonst geht der zweite Klick verloren). Docker-UI: `server`-Binärdatei + kleines Python-WebKit-Fenster (`python3-gi`)
  laden und per `run_javascript` skripten; Zustände als Marken ins Server-Log schreiben (`call('STAGE_x')` → „Unbekannter Befehl STAGE_x“) und darauf mit `grep` warten.
  Fallstricke dabei: `/tmp` kann zwischen Sitzungen geleert sein (Testdateien vor `docker run -v` neu anlegen, sonst entsteht ein root-Ordner mit dem Dateinamen, der nur über
  `docker run -u root … rmdir` wieder wegkommt); Marken-Namen dürfen kein `/` enthalten (die Route `/api/:cmd` greift sonst nicht); jede Wartestelle im Screenshot-Skript mit Zeitgrenze versehen.
  Testskripte nie in `index.html` im Projekt lassen (Original vorher sichern, danach wiederherstellen und `grep STAGE_` prüfen).
- Shell ist **zsh**: kein Word-Splitting bei `$VAR` (Header als eigene Argumente übergeben), `rm *.png` bricht bei „no matches“ ab (`find … -delete`), `c` ist ein Alias.
  Bei `docker run -v /tmp/datei:/ziel` muss die Datei vorher existieren (sonst legt Docker einen root-Ordner an).
- Testdaten: echtes Hörbuch (67 MP3, 16:32 h), nur lesend einbinden – Pfad in der Notiz-Datenbank (`test-audiobook-folder`):
  `data/Luke Richardson - Eden Black Archäologie-Thriller 04 - The Titanic Deception (ungekürzt)/` (relativ zum Projektordner; `data/` ist in `.gitignore`).
  Ausgabe nur nach `dist/test/` (ist in `.gitignore`), nie in den Quellordner. Die Beispiel-ASIN dazu: `B0HGN4CQFW` (Region `de`).
- `dist/` enthält das fertige AppImage und `dist/test/` Testausgaben (kann gelöscht werden). Vor dem Löschen von Dateien in `dist/` erst nachsehen, was dort liegt (eine Test-M4B wurde schon einmal versehentlich entfernt).

## Stand der Prüfung

Alle Tests grün (16). Desktop-App und Docker-Oberfläche wurden im echten Fenster bzw. WebKit durchgespielt (hell/dunkel, 1200×860 und 1024×700, Drop, Sortieren,
Kapitel-Validierung, Online-Dialog, Encode, Abbruch mit Rückfrage, Fertig/Fehler, Tastenkürzel). Die Docker-Oberfläche testet der Nutzer in Chrome und Firefox. Nicht auf Windows/macOS getestet.
