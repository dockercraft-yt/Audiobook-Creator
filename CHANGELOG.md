# Änderungsprotokoll

Alle nennenswerten Änderungen am Audiobook Creator. Das Format orientiert sich an [Keep a Changelog](https://keepachangelog.com/de/1.1.0/),
die Versionsnummer steht in `VERSION`, `Cargo.toml` und `src-tauri/tauri.conf.json` (muss überall übereinstimmen).

## [Unveröffentlicht]

### Geplant
- Projekt ins GitHub-Repository bringen (`dockercraft-yt/Audiobook-Creator`), MIT-Lizenz samt Drittanbieter-Hinweisen (FFmpeg: LGPL im Windows-Installer, GPL im Docker-Image).
- README auf Englisch (Standard) und Deutsch.
- Release-Workflow für alle Apps (Linux, Windows, macOS, Docker-Image), der nur bei einer Änderung von `VERSION` ein Release erzeugt.
- Übersetzungen der Oberfläche (Englisch und Deutsch, erweiterbar).
- Logo und App-Icon (SVG, Icon-Satz, Favicon).
- Windows-Installer auf einem echten Windows prüfen; Sortieren der Dateiliste per Ziehen unter Windows absichern.
- macOS-Build (noch nie gebaut).
- Noch kleineres Docker-Image durch einen eigenen Minimal-FFmpeg-Build (heute 219 MB, davon ca. 211 MB das Alpine-FFmpeg); würde auch die GPL-Frage entschärfen.
- Entscheidung, wie sich die Kapitel verhalten sollen, wenn Dateien hinzukommen, wegfallen oder umsortiert werden.

## [0.1.0] – 2026-12-19

Erste lauffähige Version.

### Hinzugefügt

**Kern (FFmpeg)**
- M4B-Erstellung aus mehreren Quelldateien: MP3, M4A, M4B, AAC, FLAC, OGG, Opus, WAV, WMA; Ordner werden rekursiv und natürlich sortiert eingelesen.
- Kodierung mit **AAC-LC** (echte M4B-Datei, Marke „M4B“), **Opus** (MP4-Container) oder **Kopieren** ohne Neukodierung; Bitrate, Mono/Stereo und Samplerate einstellbar.
  Gemischte Quellen (Samplerate, Kanäle) werden automatisch angeglichen.
- **Kapitel:** nach Quelldateien, aus Text oder CUE-Sheet, aus den Kapiteln einer vorhandenen M4B, per Online-Abgleich.
- **Cover** (JPG/PNG) wird eingebettet.
- **Tags:** Titel, Album, Autor, Albuminterpret, Erzähler, Jahr, Genre, Beschreibung, Serie und Band (`series`, `series-part`, `show`, `grouping`, `track`, Movement-Atome) sowie ASIN.
  Die freien Tags schreibt die App nach dem Kodieren selbst, weil FFmpeg sonst das Cover weglässt; ein Test stellt sicher, dass das Audio dadurch bitgenau unverändert bleibt.
- **Online-Abgleich** über den Audible-Katalog (Suche nach Titel, Autor oder ASIN, zehn Regionen) und Audnexus (Metadaten, Cover, Kapitel; optional ohne das Audible-Intro). Übersetzer u. Ä. werden aus den Autoren gefiltert.
- Fortschritt, Abbrechen und Fehlerauswertung (letzte FFmpeg-Zeilen); der Ausgabeordner wird vorab geprüft, halbfertige Dateien werden beim Abbruch oder Fehler entfernt.
- **Logging** mit Pegel über `ABC_LOG`, optional in eine Datei; die Desktop-App schreibt eine Logdatei mit einfacher Rotation (ab 5 MB).

**Oberfläche** (eine Datei `crates/server/web/index.html`, ohne Framework und Build-Schritt, hell und dunkel)
- Raster aus Kopfzeile, Sidebar (Quelldateien), Hauptbereich (Buch, Kapitel) und immer sichtbarer Fußleiste (Kodierung, Ausgabe, „Hörbuch erstellen“); nach dem Layout-Mockup in `docs/ui/`.
- Dateiliste mit Sortieren per Ziehen und ↑/↓, Hinweis bei gemischten Formaten, „Alle entfernen“; Kapiteltabelle mit Live-Validierung, „+ Kapitel“ und Menü „Kapitel erzeugen“.
- Online-Dialog mit Treffern, Laufzeit-Abgleich und Auswahl, was übernommen wird (Metadaten, Cover, Kapitel, Intro abziehen).
- Fortschrittszeile mit Restzeit, Ergebniszeile (Fertig, Fehler, Abgebrochen), Abbrechen mit Rückfrage; Tastenkürzel Strg+O, Strg+F, Strg+Enter, Esc.
- Titelvorschlag aus dem Ordnernamen; bei gleichen Dateinamen (z. B. CD1/CD2) nennt die Dateizeile den Ordner.

**Desktop-App (Tauri)**
- Läuft **ohne Server und ohne Netzwerk-Port**: Die Oberfläche ruft die Programmlogik direkt über einen Tauri-Befehl auf. Native Dateidialoge, Ziehen von Dateien, Ordnern, Bildern und Kapiteldateien ins Fenster.
- Linux-AppImage. Windows-Installer (NSIS) per Cross-Build im Container (`scripts/build-windows.sh`) mit mitgeliefertem, gepinntem FFmpeg 9.1 (LGPL, Prüfsumme verifiziert).
  Unter Windows starten ffmpeg/ffprobe ohne Konsolenfenster.

**Docker-Webserver**
- Eigene Anmeldeseite mit Sitzungs-Cookie (`HttpOnly`, `SameSite=Strict`, bei HTTPS `Secure`), Sitzungsablauf (`ABC_SESSION_HOURS`), verzögerte Fehlversuche, Benutzer `ABC_USER`, Passwort `ABC_PASSWORD`/`ABC_PASSWORD_FILE`;
  `ABC_AUTH=off` schaltet den Login komplett aus. Basic Auth bleibt für Skripte möglich.
- **Abmelden bricht laufende Konvertierungen ab** (nur mit gültiger Sitzung). Nach dem Neuladen der Seite zeigt die Oberfläche einen laufenden Auftrag wieder an;
  ein zweiter Auftrag auf dieselbe Ausgabedatei wird abgelehnt.
- **Auswahl-Dialog für Server-Dateien** mit Brotkrumen, Mehrfachauswahl über Ordner hinweg, „Alle Audiodateien“, Markierung „im Projekt“ und den Modi Dateien, Ordner, Cover und Kapitel-Datei.
- Dateizugriff auf `/data` beschränkbar (`ABC_ROOT`); `POST /api/<Befehl>` mit JSON-Pflicht; Port standardmäßig nur an `127.0.0.1`.
- Docker-Image mit statisch gebauter App auf Alpine mit FFmpeg: **219 MB** (vorher 770 MB mit Debian).

**Entwicklung**
- Alles läuft in Containern (`compose.dev.yml`, `Dockerfile.dev`, `Dockerfile.windows`); Tests für Kern, Server und Online-Parser, darunter echte Encodes und der Anmelde-/Abbruch-Ablauf.
- `README.md`, `CLAUDE.md` (Arbeitsnotizen), `docs/ui/LAYOUT-SPEC.md` und `docs/ui/layout-mockup.html`.

### Entschieden / nicht enthalten
- **HE-AAC** wird nicht unterstützt (bräuchte `libfdk_aac`).
- Kein Upload von Dateien im Browser: Die Hörbücher liegen im Docker-Betrieb bereits in `./data`.
- Die Gesamtzahl einer Serie („von X“) liefert Audible nicht und wird von Hand eingetragen.

### Bekannte Einschränkungen
- Der Windows-Installer ist **unsigniert** (SmartScreen warnt) und wurde noch **nicht auf einem echten Windows** gestartet; die WebView2-Laufzeit lädt der Installer bei Bedarf nach.
- Die Oberfläche wurde in WebKit geprüft (Desktop-App, Docker-Test), nicht in Chrome oder Firefox.
- Sitzungen und laufende Aufträge liegen im Speicher und gehen bei einem Neustart des Docker-Containers verloren.
