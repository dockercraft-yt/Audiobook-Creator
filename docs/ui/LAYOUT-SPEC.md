# Layout specification of the user interface

Applies to `crates/server/web/index.html`. The reference for layout, looks and behaviour is the clickable prototype
[`layout-mockup.html`](layout-mockup.html) (open in a browser, “Mockup tweaks” bottom right for desktop/Docker, light/dark, empty/demo, error case).
The mockup contains demo data and no real logic: do not take over the demo data or the tweaks panel.
Compared with the original mockup, its CSS has the extra line `.enc #codec { width: 150px; }` after `.enc select.field { width: auto; }`.

State of the implementation and deliberate deviations: see section 7.

## 1. Constraints (not negotiable)

- Only change the user interface. Rust code, API commands and data model stay unchanged.
- One file `crates/server/web/index.html`, vanilla HTML/CSS/JS, no frameworks, no CDN, no build step (Tauri and Docker ship the same file).
- `call(cmd, args)` stays the only bridge to the logic (Tauri `invoke('api')` or `POST /api/<cmd>`).
  Commands used: `browse`, `probe`, `chapters_files`, `chapters_import`, `cover_data`, `online_search`, `online_book`, `online_cover`, `encode`, `job`, `cancel`. No new commands.
- The `project()` object for `encode` stays unchanged (`files`, `chapters`, `metadata`, `cover`, `settings`, `output`).
- Desktop (`window.__TAURI__` present): native dialogs of the operating system.
  Docker/browser: the same buttons, but an own **picker dialog for files on the server** (see 2.2.1) instead of the native dialogs.
  Hide elements with the class `native` (only “Save as …”) in Docker mode.
- Keep escaping all dynamic text with `esc()` (file names, online results, error messages).
- **Languages:** English (default and fallback) and German. All visible texts go through the dictionary `L` / `t(key)` in `index.html`
  (static elements use `data-i18n…` attributes). The language follows the browser, can be switched in the header and is stored in `localStorage`.
  Error messages from the program logic are English and translated for German in `DE_ERRORS`. The texts quoted in this document are the English ones.

## 2. Structure

- `body`: grid with three rows (`44px 1fr auto`), `overflow: hidden`. Only the sidebar list and the main area scroll.
- Middle part: grid `340px 1fr` (below 1080 px width: `290px 1fr`).
- The footer is always visible, “Create audiobook” never scrolls away.

### 2.1 Header

- App name on the left, next to it dimmed “· <title> · <total duration>” (live from the title field and the file list).
- On the right the language switcher, “Sign out” (only with an active login) and a small label “Desktop” or “Docker · Browser”.

### 2.2 Sidebar “Sources”

- **Desktop:** heading “Source files”, buttons “Files …” / “Folder …” (native dialogs, naturally sorted).
- **Docker:** the same sidebar with the same buttons “Files …” / “Folder …” – **no tabs**. The buttons open the picker dialog (2.2.1);
  after “Add” the file list is up to date at once.
- **Summary line:** “12 files” on the left, total duration on the right (monospace).
- **File entry with two lines:**
  - Line 1: handle ⋮⋮, number, file name (one line, ellipsis, full name in `title`), duration on the right.
  - Line 2 dimmed: “codec · mono/stereo · 44.1 kHz · 64k”.
  - On hover/focus show the buttons ↑ ↓ ✕ on the right (absolutely positioned, covering the duration).
  - Sorting by drag & drop (HTML5 `draggable`) with an insert marker as an accent line above the target. ↑/↓ stay for the keyboard.
- **Empty state:** dashed drop zone “Drag audio files or folders here”. A click acts like “Files …”.
  In Docker mode the text is “Add audio files from the server · Click to choose …” (there is no dragging from outside).
- **Hint** (yellow, above the list) with mixed codecs: “Mixed formats – ‘Copy’ is not possible with these.”
- **Foot:** “Sorted naturally (2 before 10)” and “Remove all” (ghost button).

#### 2.2.1 Picker dialog for server files (Docker/browser only)

Modal `<dialog>` (max. 720 px wide), opened by “Files …”, “Folder …”, the drop zone, the empty cover and “Open chapter file …”.
It uses the command `browse`; the same selection logic serves four modes:

| Mode | Trigger | Shows | Selection | Confirm |
|---|---|---|---|---|
| Files | “Files …”, drop zone, Ctrl+O | folders + audio files | multiple (check boxes, across folders) | “Add” → `probe` |
| Folder | “Folder …” | folders + audio files (greyed out) | the current folder | “Add folder” → `probe` (recursive, naturally sorted) |
| Image | empty cover | folders + JPG/PNG | one file (double click takes it) | “Select” → cover |
| Chapters | menu “Open chapter file …” | folders + .cue/.txt | one file (double click takes it) | “Import” → chapter import |

- **Head:** title per mode, ✕. **Path** as breadcrumbs (not clickable above the server root `ABC_ROOT`). Entries with the type label `DIR`, `AUDIO`, `IMG`, `CH`.
- **Files mode:** bar “All audio files in this folder (n)”; files already in the project are greyed out with “in project” and do not count.
- **Foot:** number of selected files (folder mode: the path), “Cancel”, primary button. While confirming it shows “Reading …” and the dialog stays open until reading is finished;
  it only closes on success. **Errors** (e.g. a broken file) appear in red inside the dialog, the selection is kept.
- **Start folder:** the last visited folder; for image and chapter file the folder of the first project file. If it is missing, the server root.
- Esc and ✕ close. Fully usable by keyboard (rows focusable, Enter/Space selects or opens).
- **Title suggestion** after adding (only with an empty title field): single file → file name, folder → folder name, several files → name of their folder.
- Identical file names in the project list (e.g. `01.mp3` in CD1 and CD2) also name the folder in the second line; the full path is in the tooltip.

### 2.3 Area “Book”

- Heading “BOOK” (small, upper case, dimmed), on the right the button “Look up online …”.
- Card with two columns: cover (184 px square) | metadata grid (6 columns).
- **Empty cover:** dashed area “Cover – drag an image here or click”. A click opens the file dialog on the desktop, the picker dialog (image mode, 2.2.1) in Docker mode.
- **Cover set:** image (`object-fit: cover`, rounded), the file name below. On hover ✕ top right to remove it.
- **Metadata** (label above the field):
  - Title (4/6) · Year (2/6)
  - Author (3/6) · Narrator (3/6)
  - Series (3/6) · Book [ ] of [ ] (3/6)
  - Genre (3/6, placeholder “Audiobook”) · ASIN (3/6, label “(optional)”)
  - Description (6/6) as a textarea with 3 lines. Keep the line breaks from Audnexus.
- After “Apply” in the online lookup highlight the card briefly (1.2 s background fade).

### 2.4 Area “Chapters”

- **Head:** “CHAPTERS”, count, status badge, on the right “+ Chapter” (ghost) and the menu “Generate chapters ▾” with:
  - “From source files”, below it indented the check box “Titles from file tags”
  - “From first file” (existing chapters, e.g. from an M4B)
  - divider
  - “Paste text / CUE …”: shows a monospace textarea with “Cancel”/“Apply” above the table
  - “Open chapter file …” (desktop: native dialog, Docker: picker dialog in chapter mode)
  - The menu closes on a click outside and with Esc.
- **Table:** # | Start | Title | Length | ✕
  - Start as a monospace input `hh:mm:ss`. Re-sort after a change.
  - Length computed (next start or total duration minus start), display only.
  - Inputs borderless, border only on hover/focus. ✕ only on hover/focus of the row.
  - “+ Chapter” appends a chapter 60 s after the last one and focuses its title.
  - Generated titles use the word of the current language (“Chapter 1” / “Kapitel 1”), because they are written into the file.
- **Live validation in the head:**
  - red “Chapter is beyond the end” if a start is ≥ total duration; the rows concerned are red
  - yellow “First chapter does not start at 0”
- **Empty state:** dashed box “No chapters yet.” with the buttons “From source files” (disabled without files), “Paste text / CUE …” and “Look up online …”.

### 2.5 Footer “Encoding + output”

- Grid `auto | 1fr | auto`:
  1. **Codec** (AAC-LC / Opus (no Apple Books) / Copy (no re-encoding)), **Bitrate** as a select (32, 48, 64, 96, 128, 192 kbps, default 64), **Channels**, **Sample rate**.
     With “Copy”, bitrate, channels and sample rate are disabled. Next to it, dimmed, the estimated size ≈ duration × bitrate / 8.
  2. **Output:** path field (filled automatically) and “Save as …” (desktop only).
  3. Primary button **“Create audiobook”**, the only accent button of the page. Disabled without files or output path.
- **While encoding** a progress line replaces the footer: bar over the full width · “29% · 00:01:12 elapsed · about 00:02:40 left” · “Cancel”.
  Remaining time = elapsed / progress − elapsed, shown only from 2 %. Inputs in sidebar and main area are disabled meanwhile.
- **Reload and sign-out during a conversion:** the interface remembers the running job (`sessionStorage`). After reloading the page the footer shows
  progress and “Cancel” again (inputs stay locked, the project data itself is not restored). **Signing out cancels a running conversion:**
  the server ends all running jobs on sign-out (only with a valid session), the interface asks first. A second job on the same output file is rejected.
- **“Cancel” asks first** (desktop through `TAURI.dialog.ask`, browser through `confirm`): “Cancel the conversion? The half-finished file is discarded.”
- **Result line** above the footer until “OK” is clicked: green “Done – <path>”, red “Error” with the message in monospace, grey “Cancelled – No file was written.”
- All other errors (probe, import and so on) also appear there as a red line.

### 2.6 Dialog “Online lookup” (`<dialog>`, modal, max. 760 px wide)

- **Head:** “Online lookup Audible / Audnexus”. ✕ and Esc close.
- **Search line:** field (prefilled with the ASIN or “title author”), region (de, us, uk, fr, it, es, ca, au, jp, in), “Search”. If the field is prefilled, search at once.
- **Results** (scrollable, max. 46vh): thumbnail 52 px · title in bold – subtitle · “authors · Narrator: … · series book · year · language” · on the right the runtime and a badge:
  green “Runtime matches” or yellow “Files +hh:mm:ss” / “Files −hh:mm:ss”.
  A click selects (accent background), a double click applies directly.
- **Foot:** “Apply:” with the check boxes Metadata / Cover / Chapters / Subtract intro (with tooltip), on the right the primary button “Apply” (disabled without a selection).
- While `online_book` loads, the button shows “Loading …” and is disabled. Then the dialog closes;
  notes such as “no chapters at Audnexus” appear as a result line.

## 3. Design

- Calm and dense, no emojis, no gradients.
- Font `system-ui`. Times and durations in monospace with `tabular-nums`.
- Colours as CSS variables, light and dark via `prefers-color-scheme` (values from `:root` / `[data-theme=dark]` in the mockup):

  | Role | Light | Dark |
  |---|---|---|
  | Background | `#f6f5f3` | `#1b1b1a` |
  | Surface | `#ffffff` | `#242423` |
  | Line | `#dddbd6` | `#383735` |
  | Text | `#1d1d1b` | `#ecebe7` |
  | Muted | `#6b6a66` | `#9c9a94` |
  | Accent (copper) | `#b4561f` | `#e08a4f` |
  | OK / warning / error | `#2f7d4f` / `#9a6a00` / `#b3261e` | `#6cc48f` / `#e2b54a` / `#f08a80` |

  Status colours each with a light background tone (`--ok-soft`, `--warn-soft`, `--err-soft`).
  Exactly **one** accent: only for the primary button, focus ring, selection and progress.
- Radius 6 px (fields/buttons), 10 px (cards/tables), 12 px (dialog).
- Visible focus ring (2 px accent) on all controls. `prefers-reduced-motion` switches animations off.

## 4. Keyboard

Ctrl+O add files · Ctrl+F online lookup · Ctrl+Enter create audiobook · Esc closes menu/dialog · Enter in the search field searches.

## 5. Drag & drop (desktop)

- Tauri v2 does not deliver file paths through the HTML5 `drop`, but through `window.__TAURI__.webview.getCurrentWebview().onDragDropEvent(e => …)`
  with `e.payload.type === 'drop'` and `e.payload.paths`. `withGlobalTauri` is already on.
- Audio/folder → `probe` (append to the list), .jpg/.png → cover, .cue/.txt → chapter import.
- In Docker mode there is no file drag & drop from outside, only sorting the list.

## 6. Acceptance

- [ ] Desktop app and Docker use the same file; same buttons in both modes: native dialogs on the desktop, the picker dialog in Docker mode (no tabs); only “Save as …” is desktop only.
- [ ] In the default window 1200×860 and at 1024×700, “Create audiobook” is visible without scrolling.
- [ ] Drag & drop and ↑/↓ change file list and `project().files` alike.
- [ ] Chapter validation reacts at once to changes of files and start times.
- [ ] Progress, cancel, error and success appear in the footer; afterwards the UI is usable again.
- [ ] Light and dark mode follow the system.
- [ ] Both languages show no untranslated texts.
- [ ] `cargo test` still passes.

## 7. State of the implementation and deliberate deviations

The acceptance items (section 6) were run through in the real desktop window (Linux, Xvfb) and, for Docker mode, in WebKitGTK; the Docker interface is also used in Chrome and Firefox.
Windows and macOS have not been tested.

Deviations from the wording of the original specification (with reason):

| Item | Implementation | Reason |
|---|---|---|
| “Sign out” | button in the header, only visible with an active login (`window.ABC_AUTH`) | belongs to the login page rework |
| `<body>` tag, theme | `<body>` stays exactly without attributes, light/dark only via `prefers-color-scheme` (no `[data-theme]`) | the server inserts `window.ABC_AUTH` by text replacement after the first `<body>` |
| Docker: choosing files | picker dialog (2.2.1) instead of the originally planned tabs “Project / Server files” | user decision after trying it: switching tabs, single clicks and a list that did not update at once were annoying |
| Docker empty state of the drop zone | text “Add audio files from the server”, a click opens the picker dialog | a browser allows no dragging from outside |
| Cover click in Docker mode | opens the picker dialog in image mode | same behaviour as on the desktop |
| Title suggestion | folder name with several files or a folder | the file name (e.g. “01”) is useless as a book title |
| Identical file names | folder name in the second line of the file entry | otherwise indistinguishable (CD1/CD2) |
| “Runtime matches” for results | ±60 s instead of 5 s | the search (`online_search`) only returns whole minutes (`runtime_min`) |
| Chapter start | `hh:mm:ss`, with fractions of a second additionally `.mmm` | Audnexus times must not lose precision when edited |
| Sample rate | choice of 16000, 22050, 24000, 32000, 44100, 48000 Hz | the mockup only knew three values |
| Mixed formats | hint with differing codec, sample rate **or** channel count | copy mode in the core needs all three to be equal |
| Info line after “Apply” | besides errors there is a neutral result line “Applied: …” | shows notes such as “no chapters at Audnexus” |

Known risk: on Windows Tauri (`dragDropEnabled`) intercepts dragging inside the window, so the HTML5 sorting of the file list may fail there (↑/↓ works everywhere).
