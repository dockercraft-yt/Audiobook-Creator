# Layout-Spezifikation der Oberfläche

Gilt für `crates/server/web/index.html`. Referenz für Layout, Optik und Verhalten ist der Klick-Prototyp
[`layout-mockup.html`](layout-mockup.html) (im Browser öffnen, unten rechts „Mockup-Tweaks“ für Desktop/Docker, Hell/Dunkel, Leer/Demo, Fehlerfall).
Der Mockup enthält Demo-Daten und keine echte Logik: keine Demo-Daten und nicht das Tweaks-Panel übernehmen.
Gegenüber dem ursprünglichen Mockup ist dort in der CSS nach `.enc select.field { width: auto; }` die Zeile `.enc #codec { width: 150px; }` ergänzt.

Stand der Umsetzung und bewusste Abweichungen: siehe Abschnitt 7.

## 1. Rahmenbedingungen (nicht verhandelbar)

- Nur die Oberfläche ändern. Rust-Code, API-Befehle und Datenmodell bleiben unverändert.
- Eine Datei `crates/server/web/index.html`, Vanilla HTML/CSS/JS, keine Frameworks, kein CDN, kein Build-Schritt (Tauri und Docker liefern dieselbe Datei aus).
- `call(cmd, args)` bleibt die einzige Brücke zur Logik (Tauri `invoke('api')` bzw. `POST /api/<cmd>`).
  Genutzte Befehle: `browse`, `probe`, `chapters_files`, `chapters_import`, `cover_data`, `online_search`, `online_book`, `online_cover`, `encode`, `job`, `cancel`. Keine neuen Befehle.
- Das `project()`-Objekt für `encode` bleibt unverändert (`files`, `chapters`, `metadata`, `cover`, `settings`, `output`).
- Desktop (`window.__TAURI__` vorhanden): native Dialoge des Betriebssystems.
  Docker/Browser: dieselben Knöpfe, aber ein eigener **Auswahl-Dialog für Dateien auf dem Server** (siehe 2.2.1) statt der nativen Dialoge.
  Elemente mit Klasse `native` (nur „Speichern unter …“) im Docker-Modus verstecken.
- Alle dynamischen Texte weiter über `esc()` escapen (Dateinamen, Online-Treffer, Fehlermeldungen).
- UI-Sprache Deutsch, Umlaute korrekt.

## 2. Aufbau

- `body`: Grid mit drei Zeilen (`44px 1fr auto`), `overflow: hidden`. Nur die Sidebar-Liste und der Hauptbereich scrollen.
- Mittelteil: Grid `340px 1fr` (unter 1080 px Breite: `290px 1fr`).
- Die Fußleiste ist immer sichtbar, „Hörbuch erstellen“ wird nie weggescrollt.

### 2.1 Kopfzeile

- Links App-Name, daneben gedimmt „· <Titel> · <Gesamtdauer>“ (live aus dem Titelfeld und der Dateiliste).
- Rechts ein kleines Etikett „Desktop“ bzw. „Docker · Browser“.

### 2.2 Sidebar „Quellen“

- **Desktop:** Überschrift „Quelldateien“, Buttons „Dateien …“ / „Ordner …“ (native Dialoge, natürlich sortiert wie bisher).
- **Docker:** dieselbe Sidebar mit denselben Knöpfen „Dateien …“ / „Ordner …“ – **keine Tabs**. Die Knöpfe öffnen den Auswahl-Dialog (2.2.1);
  nach „Hinzufügen“ ist die Dateiliste sofort aktuell.
- **Summenzeile:** „12 Dateien“ links, Gesamtdauer rechts (Monospace).
- **Dateieintrag zweizeilig:**
  - Zeile 1: Griff ⋮⋮, Nummer, Dateiname (einzeilig, Ellipsis, voller Name im `title`), Dauer rechts.
  - Zeile 2 gedimmt: „codec · Mono/Stereo · 44,1 kHz · 64k“.
  - Bei Hover/Fokus die Buttons ↑ ↓ ✕ rechts einblenden (absolut positioniert, verdecken die Dauer).
  - Sortieren per Drag & Drop (HTML5 `draggable`) mit Einfügemarke als Akzentlinie über dem Ziel. ↑/↓ bleiben für die Tastatur.
- **Leerzustand:** gestrichelte Drop-Zone „Audiodateien oder Ordner hierher ziehen“. Ein Klick darauf wirkt wie „Dateien …“.
  Im Docker-Modus lautet der Text „Audiodateien vom Server hinzufügen · Klicken zum Auswählen …“ (es gibt kein Ziehen von außen).
- **Hinweis** (gelb, über der Liste) bei gemischten Codecs: „Gemischte Formate – ‚Kopieren‘ ist dafür nicht möglich.“
- **Fuß:** „Natürlich sortiert (2 vor 10)“ und „Alle entfernen“ (Ghost-Button).

#### 2.2.1 Auswahl-Dialog „Dateien vom Server“ (nur Docker/Browser)

Modaler `<dialog>` (max. 720 px breit), geöffnet von „Dateien …“, „Ordner …“, der Drop-Zone, dem leeren Cover und „Kapitel-Datei öffnen …“.
Er nutzt den Befehl `browse`; dieselbe Auswahl-Logik gilt für vier Modi:

| Modus | Auslöser | Zeigt | Auswahl | Bestätigen |
|---|---|---|---|---|
| Dateien | „Dateien …“, Drop-Zone, Strg+O | Ordner + Audiodateien | Mehrfach (Häkchen, über Ordner hinweg) | „Hinzufügen“ → `probe` |
| Ordner | „Ordner …“ | Ordner + Audiodateien (ausgegraut) | der aktuelle Ordner | „Ordner hinzufügen“ → `probe` (rekursiv, natürlich sortiert) |
| Bild | leeres Cover | Ordner + JPG/PNG | eine Datei (Doppelklick übernimmt) | „Auswählen“ → Cover |
| Kapitel | Menü „Kapitel-Datei öffnen …“ | Ordner + .cue/.txt | eine Datei (Doppelklick übernimmt) | „Importieren“ → Kapitel-Import |

- **Kopf:** Titel je Modus, ✕. **Pfad** als Brotkrumen (oberhalb der Server-Wurzel `ABC_ROOT` nicht klickbar). Einträge mit Typ-Etikett `DIR`, `AUDIO`, `BILD`, `KAP`.
- **Dateien-Modus:** Leiste „Alle Audiodateien in diesem Ordner (n)“; schon im Projekt enthaltene Dateien sind ausgegraut mit „im Projekt“ und zählen nicht mit.
- **Fuß:** Anzahl der Auswahl (Ordner-Modus: der Pfad), „Abbrechen“, Primärbutton. Beim Bestätigen zeigt er „Lese …“ und der Dialog bleibt offen, bis das Einlesen fertig ist;
  er schließt erst bei Erfolg. **Fehler** (z. B. defekte Datei) erscheinen rot im Dialog, die Auswahl bleibt erhalten.
- **Startordner:** zuletzt besuchter Ordner (zum Weitermachen); bei Bild und Kapitel-Datei der Ordner der ersten Projektdatei. Fehlt er, die Server-Wurzel.
- Esc und ✕ schließen. Alles per Tastatur bedienbar (Zeilen fokussierbar, Enter/Leertaste wählt oder öffnet).
- **Titelvorschlag** nach dem Hinzufügen (nur bei leerem Titelfeld): einzelne Datei → Dateiname, Ordner → Ordnername, mehrere Dateien → Name ihres Ordners.
- Gleiche Dateinamen in der Projektliste (z. B. `01.mp3` in CD1 und CD2) nennen in der zweiten Zeile zusätzlich den Ordner; der volle Pfad steht im Tooltip.

### 2.3 Bereich „Buch“

- Überschrift „BUCH“ (klein, versal, gedimmt), rechts der Button „Online abgleichen …“.
- Karte mit zwei Spalten: Cover (184 px quadratisch) | Metadaten-Grid (6 Spalten).
- **Cover leer:** gestrichelte Fläche „Cover – Bild hierher ziehen oder klicken“. Klick öffnet im Desktop den Dateidialog, im Docker-Modus den Auswahl-Dialog (Modus Bild, 2.2.1).
- **Cover gesetzt:** Bild (`object-fit: cover`, abgerundet), darunter der Dateiname. Bei Hover ✕ oben rechts zum Entfernen.
- **Metadaten** (Label über dem Feld):
  - Titel (4/6) · Jahr (2/6)
  - Autor (3/6) · Erzähler (3/6)
  - Serie (3/6) · Band [ ] von [ ] (3/6)
  - Genre (3/6, Platzhalter „Audiobook“) · ASIN (3/6, Label „(optional)“)
  - Beschreibung (6/6) als Textarea mit 3 Zeilen. Zeilenumbrüche aus Audnexus nicht mehr zu Leerzeichen zusammenziehen.
- Nach „Übernehmen“ im Online-Abgleich die Karte kurz hervorheben (1,2 s Hintergrund-Fade).

### 2.4 Bereich „Kapitel“

- **Kopf:** „KAPITEL“, Anzahl, Status-Badge, rechts „+ Kapitel“ (Ghost) und das Menü „Kapitel erzeugen ▾“ mit:
  - „Nach Quelldateien“, darunter eingerückt die Checkbox „Titel aus Datei-Tags“
  - „Aus erster Datei“ (vorhandene Kapitel, z. B. aus M4B)
  - Trennlinie
  - „Text / CUE einfügen …“: blendet über der Tabelle eine Monospace-Textarea mit „Abbrechen“/„Übernehmen“ ein
  - „Kapitel-Datei öffnen …“ (Desktop: nativer Dialog, Docker: Auswahl-Dialog im Modus Kapitel)
  - Das Menü schließt bei Klick außerhalb und mit Esc.
- **Tabelle:** # | Start | Titel | Länge | ✕
  - Start als Monospace-Input `hh:mm:ss` (`parse()` wie bisher). Nach einer Änderung neu sortieren.
  - Länge berechnet (nächster Start bzw. Gesamtdauer minus Start), nur Anzeige.
  - Inputs randlos, Rahmen erst bei Hover/Fokus. ✕ nur bei Hover/Fokus der Zeile.
  - „+ Kapitel“ hängt ein Kapitel 60 s nach dem letzten an und fokussiert dessen Titel.
- **Live-Validierung im Kopf:**
  - rot „Kapitel liegt hinter dem Ende“, wenn ein Start ≥ Gesamtdauer ist; betroffene Zeilen rot hinterlegt
  - gelb „Erstes Kapitel beginnt nicht bei 0“
- **Leerzustand:** gestrichelte Box „Noch keine Kapitel.“ mit den Buttons „Nach Quelldateien“ (ohne Dateien deaktiviert), „Text / CUE einfügen …“ und „Online abgleichen …“.

### 2.5 Fußleiste „Kodierung + Ausgabe“

- Grid `auto | 1fr | auto`:
  1. **Codec** (AAC-LC / Opus (kein Apple Books) / Kopieren (ohne Neukodierung)), **Bitrate** als Select (32, 48, 64, 96, 128, 192 kbps, Default 64), **Kanäle**, **Samplerate**.
     Bei „Kopieren“ sind Bitrate, Kanäle und Samplerate deaktiviert. Daneben gedimmt die geschätzte Größe ≈ Dauer × Bitrate / 8.
  2. **Ausgabe:** Pfadfeld (füllt sich automatisch wie bisher) und „Speichern unter …“ (nur Desktop).
  3. Primärbutton **„Hörbuch erstellen“**, der einzige Akzent-Button der Seite. Deaktiviert ohne Dateien oder Ausgabepfad.
- **Während des Kodierens** ersetzt eine Fortschrittszeile die Fußleiste: Balken über die volle Breite · „29 % · 00:01:12 vergangen · noch ca. 00:02:40“ · „Abbrechen“.
  Restzeit = vergangen / progress − vergangen, erst ab 2 % anzeigen. Eingaben in Sidebar und Hauptbereich sind währenddessen disabled.
- **Neuladen und Abmelden während einer Konvertierung:** Die Oberfläche merkt sich den laufenden Job (`sessionStorage`). Nach dem Neuladen der Seite zeigt die Fußleiste wieder
  Fortschritt und „Abbrechen“ (Eingaben bleiben gesperrt, die Projektdaten selbst werden nicht wiederhergestellt). **Abmelden bricht eine laufende Konvertierung ab:**
  der Server beendet beim Abmelden alle laufenden Jobs (nur mit gültiger Sitzung), die Oberfläche fragt vorher nach. Ein zweiter Job auf dieselbe Ausgabedatei wird abgelehnt.
- **„Abbrechen“ fragt nach** (Desktop über das bestehende `TAURI.dialog.ask`, Browser über `confirm`): „Vorgang abbrechen? Die halb fertige Datei wird verworfen.“
- **Ergebniszeile** über der Fußleiste, bis „OK“ geklickt wird: grün „Fertig – <Pfad>“, rot „Fehler“ mit der Meldung in Monospace, grau „Abgebrochen – Es wurde keine Datei geschrieben.“
- Auch alle anderen Fehler (Probe, Import usw.) dort als rote Zeile anzeigen. Das alte `#err` am Seitenende entfällt.

### 2.6 Dialog „Online-Abgleich“ (`<dialog>`, modal, max. 760 px breit)

- **Kopf:** „Online-Abgleich Audible / Audnexus“. ✕ und Esc schließen.
- **Suchzeile:** Feld (vorbelegt mit der ASIN oder „Titel Autor“), Region (de, us, uk, fr, it, es, ca, au, jp, in), „Suchen“. Ist das Feld vorbelegt, sofort suchen.
- **Treffer** (scrollbar, max. 46vh): Thumbnail 52 px · fett der Titel – Untertitel · „Autor · Sprecher: … · Serie Band · Jahr · Sprache“ · rechts die Laufzeit und ein Badge:
  grün „Laufzeit passt“ (|Δ| < 5 s zu den Quelldateien) oder gelb „Dateien +hh:mm:ss“ / „Dateien −hh:mm:ss“.
  Klick wählt aus (Akzent-Hintergrund), Doppelklick übernimmt direkt.
- **Fuß:** „Übernehmen:“ mit den Checkboxen Metadaten / Cover / Kapitel / Intro abziehen (Tooltip wie bisher), rechts der Primärbutton „Übernehmen“ (ohne Auswahl deaktiviert).
- Während `online_book` lädt, zeigt der Button „Lade …“ und ist deaktiviert. Danach schließt der Dialog;
  Hinweise wie „keine Kapitel bei Audnexus“ erscheinen als Ergebniszeile.

## 3. Gestaltung

- Ruhig und dicht, keine Emojis, keine Verläufe.
- Schrift `system-ui`. Zeiten und Dauern in Monospace mit `tabular-nums`.
- Farben als CSS-Variablen, hell und dunkel über `prefers-color-scheme` (Werte aus `:root` / `[data-theme=dark]` im Mockup):

  | Rolle | Hell | Dunkel |
  |---|---|---|
  | Hintergrund | `#f6f5f3` | `#1b1b1a` |
  | Fläche | `#ffffff` | `#242423` |
  | Linie | `#dddbd6` | `#383735` |
  | Text | `#1d1d1b` | `#ecebe7` |
  | Gedimmt | `#6b6a66` | `#9c9a94` |
  | Akzent (Kupfer) | `#b4561f` | `#e08a4f` |
  | OK / Warnung / Fehler | `#2f7d4f` / `#9a6a00` / `#b3261e` | `#6cc48f` / `#e2b54a` / `#f08a80` |

  Status jeweils mit hellem Hintergrundton (`--ok-soft`, `--warn-soft`, `--err-soft`).
  Genau **ein** Akzent: nur für Primärbutton, Fokusring, Auswahl und Fortschritt.
- Radius 6 px (Felder/Buttons), 10 px (Karten/Tabellen), 12 px (Dialog).
- Sichtbarer Fokusring (2 px Akzent) auf allen bedienbaren Elementen. `prefers-reduced-motion` schaltet Animationen ab.

## 4. Tastatur

Strg+O Dateien hinzufügen (Desktop) · Strg+F Online-Abgleich · Strg+Enter Hörbuch erstellen · Esc schließt Menü/Dialog · Enter im Suchfeld sucht.

## 5. Drag & Drop (Desktop)

- Tauri v2 liefert Dateipfade nicht über das HTML5-`drop`, sondern über `window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(e => …)`
  mit `e.payload.type === 'drop'` und `e.payload.paths`. `withGlobalTauri` ist bereits aktiv; prüfen, ob dafür eine Permission in
  `src-tauri/capabilities/default.json` nötig ist, und sie gegebenenfalls ergänzen.
- Audio/Ordner → `probe` (an die Liste anhängen), .jpg/.png → Cover, .cue/.txt → Kapitel-Import.
- Im Docker-Modus gibt es kein Datei-Drag & Drop von außen, dort nur das Sortieren der Liste.

## 6. Abnahme

- [ ] Desktop-App und Docker nutzen dieselbe Datei; gleiche Knöpfe in beiden Modi: am Desktop native Dialoge, im Docker-Modus der Auswahl-Dialog (keine Tabs); nur „Speichern unter …“ ist Desktop-only.
- [ ] Im Standardfenster 1200×860 und bei 1024×700 ist „Hörbuch erstellen“ ohne Scrollen sichtbar.
- [ ] Drag & Drop und ↑/↓ ändern Dateiliste und `project().files` gleich.
- [ ] Die Kapitel-Validierung reagiert sofort auf Änderungen an Dateien und Startzeiten.
- [ ] Fortschritt, Abbruch, Fehler und Erfolg erscheinen in der Fußleiste; danach ist die UI wieder bedienbar.
- [ ] Hell- und Dunkelmodus folgen dem System.
- [ ] `cargo test` läuft weiter.

## 7. Stand der Umsetzung und bewusste Abweichungen

Alle Punkte der Abnahme (Abschnitt 6) wurden im echten Desktop-Fenster (Linux, Xvfb) bzw. für den Docker-Modus in WebKitGTK durchgespielt und bestanden;
nicht geprüft sind Chrome/Firefox sowie Windows und macOS.

Abweichungen vom Wortlaut dieser Spezifikation (jeweils mit Grund):

| Punkt | Umsetzung | Grund |
|---|---|---|
| „Abmelden“ | Button in der Kopfzeile, nur sichtbar bei aktivem Login (`window.ABC_AUTH`) | Gehört zum Anmeldeseiten-Umbau, ist in der Spezifikation nicht vorgesehen |
| `<body>`-Tag, Theme | `<body>` bleibt exakt ohne Attribute, Hell/Dunkel nur über `prefers-color-scheme` (kein `[data-theme]`) | Der Server hängt `window.ABC_AUTH` per Textersetzung hinter das erste `<body>` |
| Docker: Dateiauswahl | Auswahl-Dialog (2.2.1) statt der ursprünglich vorgesehenen Tabs „Projekt / Server-Dateien“ | Nutzerentscheidung nach Praxistest: Tab-Wechsel, Einzelklicks und die nicht sofort aktualisierte Liste störten |
| Docker-Leerzustand der Drop-Zone | Text „Audiodateien vom Server hinzufügen“, Klick öffnet den Auswahl-Dialog | Im Browser gibt es kein Ziehen von außen |
| Cover-Klick im Docker-Modus | Öffnet den Auswahl-Dialog im Modus Bild | Gleiches Verhalten wie am Desktop |
| Titelvorschlag | Ordnername bei mehreren Dateien bzw. Ordner (vorher: Dateiname der ersten Datei, z. B. „01“) | Der Dateiname ist als Buchtitel nutzlos; gilt in beiden Modi |
| Doppelte Dateinamen | Ordnername in der zweiten Zeile des Dateieintrags | Sonst nicht unterscheidbar (CD1/CD2) |
| „Laufzeit passt“ bei Suchtreffern | ±60 s statt 5 s | Die Suche (`online_search`) liefert nur ganze Minuten (`runtime_min`) |
| Kapitelstart | `hh:mm:ss`, bei Sekundenbruchteilen zusätzlich `.mmm` | Audnexus-Zeiten sollen beim Bearbeiten keine Genauigkeit verlieren |
| Samplerate | Auswahl 16000, 22050, 24000, 32000, 44100, 48000 Hz (wie vor dem Umbau) | Der Mockup kannte nur drei Werte; die alte Liste soll nicht verloren gehen |
| Gemischte Formate | Hinweis bei abweichendem Codec, Samplerate **oder** Kanalzahl | Der Kopieren-Modus im Kern verlangt alle drei gleich |
| Info-Zeile nach „Übernehmen“ | Zusätzlich zu Fehlern gibt es eine neutrale Ergebniszeile „Übernommen: …“ | Ersetzt die frühere Statusmeldung des Online-Abgleichs und zeigt Hinweise wie „keine Kapitel bei Audnexus“ |

Bekanntes Risiko: Auf Windows fängt Tauri (`dragDropEnabled`) das Ziehen im Fenster ab, das HTML5-Sortieren der Dateiliste kann dort versagen (↑/↓ funktioniert überall).
