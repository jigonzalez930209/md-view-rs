# Changelog

## Unreleased

## 1.0.1 — 2026-12-31

- Windows icon fix: embedded `assets/icons/mdview.ico` and version metadata inside `mdview.exe`
  via `build.rs` (`winresource`), fixing missing taskbar, Explorer, and `.md`/`.markdown` icons.
- Runtime window icon: set `ViewportBuilder::with_icon(...)` from `assets/icons/256.png`.
- Regenerated `assets/icons/mdview.ico` to include `24×24` (125%–150% DPI) and added
  `System.AppUserModel.ID` (`org.mdview.MDView`) to the Start Menu shortcut.

## 1.0.0 — 2026-12-31

First official stable release of MD View for Windows, macOS, and Linux.

Includes everything delivered through 1.0.0-rc.25: native Markdown/text/code editing, split view,
document outline, Obsidian `![[...]]` embedded images with clean block layout, pure-Rust PDF
export and print, Mermaid 0.14 diagrams, LaTeX math, SVG, PDF/image/table/video viewers, English
and Spanish localization, Crisol 1.21 / egui 0.38, and Windows 7 compatibility.

## 1.0.0-rc.25 — 2026-12-30

- Fixed blank vertical gaps around pasted/Obsidian screenshots in paragraphs and list items by
  placing large images and unlinked after-break images on their own rows while keeping small
  inline images on the text baseline.

## 1.0.0-rc.24 — 2026-12-30

Includes 1.0.0-rc.23, whose Linux release check failed before `EPL-2.0` was added to `deny.toml`.

- Allowed `EPL-2.0` in `deny.toml` for `merman-elk-layered 0.14.0`.

## 1.0.0-rc.23 — 2026-12-30

Includes 1.0.0-rc.22, whose release run never published because of GitHub macOS runner capacity.

- Enabled `parity-svg` and `layout-elk` on `merman 0.14` so flowcharts, sequence diagrams, and
  all Tier-A Mermaid diagrams render again.
- Updated UI snapshots for `crisol 1.21.0` and `egui 0.38.1`.

## 1.0.0-rc.22 — 2026-12-30

- Obsidian embedded images: `![[image.png]]` (including pasted filenames with spaces, alt text,
  `#center` fragments, and `width` / `widthxheight` sizing) render in the reading view and
  resolve against the document directory. Code spans and non-image embeds are left untouched.
- Export as PDF and Print: **File → Export as PDF…** and **File → Print…** (and the command
  palette and keyboard menu) render Markdown with a pure-Rust PDF 1.4 writer, including embedded
  local and Obsidian images, with no webview or new dependencies.
- Updated `crisol` to `1.21.0`, `egui` / `eframe` / `egui_kittest` to `0.38.1`, `resvg` / `usvg`
  to `0.51.0`, `merman` to `0.14.0`, `ureq` to `3.6.1`, `rust_h265` to `0.5.0`, `sha2` to `0.11`,
  `toml` to `1.2`, and vendored `rfd` to `0.18.0` (retaining the Windows 7 `CoTaskMemFree` fix).
- Migrated `TextureHandle::size_vec2()` calls to `resolution_vec2()` and eliminated compiler and
  Cargo patch warnings.

## 1.0.0-rc.21 — 2026-12-24

- Document outline: the headings of a Markdown document, below the explorer. Click one to go to
  it; the current section is marked while you scroll. It also shows for a file opened without a
  folder. **View → Document outline** hides it.
- **Read**, **Edit**, and **Split** are written on the mode switch. Narrow windows keep the icons.
- Markdown wraps long lines in the editor by default; code and plain text do not. **Settings →
  Editor → Word wrap** chooses which documents wrap.
- **View → Theme** and the command palette change the theme.
- Start page: action cards with icons and shortcuts, and larger rows for recent files and folders.
- Search opens at the right and leaves the document visible. Each result takes one line, with its
  line number and the match highlighted.
- Status bar: word count for Markdown, and the path from the workspace folder.
- Small secondary text is larger in the whole app, and the command palette keeps its height while
  you type.

## 1.0.0-rc.20 — 2026-12-23

- New documents: **New** (Ctrl+N) opens an editor. It showed the start page again, and typed
  text was lost. A document without a file is Markdown, with the formatting bar, highlighting,
  the reading view, and the split view.
- Closing a tab with unsaved changes asks to save, discard, or cancel. It only reported an
  error, and there was no way to discard the changes.
- Start page: New document, Open file, Open folder, and the recent files and folders.
- File menu: **Open Recent** and **Reopen Closed Tab** (Ctrl+Shift+T). Commands that do not
  apply are dimmed instead of hidden, settings show a check mark, and menus are as wide as
  their labels (Spanish labels were cut, and the explorer's menu was 600 pt wide).
- Command palette and Quick Open: the arrow keys move the selection and commands show their
  shortcut. Quick Open lists each file once, with its path from the workspace folder.
- Search: Ctrl+F in the reading view searches the rendered document instead of switching to
  the editor, and choosing a result there scrolls the page. The result list uses the window's
  height (it stayed one row high), opening the search selects the previous text, and
  workspace results are grouped by path. Results in a document without a file open.
- Open dialog: shows every file and accepts several. Only listed extensions could be chosen.
- The formatting bar wraps in a narrow split pane instead of covering the preview. The status
  bar, title, and tab strip no longer overlap or hide the active tab in a small window.
- The window opens maximized again when it was closed maximized, and keeps its restored size.
- macOS: menus and tooltips write shortcuts as Cmd and Option. The font has no symbols for them.
- Spanish: the find panel, Go to line, the Go menu, the code Copy button, and other labels
  that were still in English.

## 1.0.0-rc.19 — 2026-12-11

- Windows and Linux: the whole empty title bar between the menus and the window controls
  moves the window, not only a 140 pt strip in its center. A large restored window could
  not be moved.
- Windows probe: a title-bar drag test and `mdview-install-check.bat`, a read-only report of
  the Start menu entries, Settings > Apps entries and Windows Installer products.

## 1.0.0-rc.18 — 2026-12-11

Includes 1.0.0-rc.17, whose release run never published.

- Settings, document saves, native dialogs, document link resolution, translations and SVG
  parsing now come from `crisol` instead of `craft-libs`. The settings file keeps its
  location and format. No `craft-*` dependency remains.
- Windows: MD View now starts on machines without OpenGL 2 (virtual machines, remote
  desktops, missing GPU drivers) by retrying with Direct3D.
- Windows: the MSI installs to `%LOCALAPPDATA%\Programs\MD View` instead of
  `Program Files (x86)`, and a release candidate replaces the installed one.
- egui, eframe and winit now come from crates.io instead of the `storytold` forks. Known
  losses: Arabic and Hebrew text is not reordered right to left, and input methods no longer
  receive the surrounding text.
- Open tabs are kept in `crisol`'s document list.
- Windows: no content offset in the undecorated window on legacy Intel HD OpenGL drivers
  (drawn +8/+30 px restored, +23 px maximized). Crisol 1.17.1 keeps the caption styles off
  and repaints after every frame change; measured at 0 px on the affected machine. A frame
  probe (`scripts/windows/`, `windows-frame.yml`, `CRISOL_FRAME_DEBUG=1`) checks it.
- macOS: ⌘Q, Quit in the Dock and logging out now ask about unsaved changes instead of ending
  the app and losing them.
- macOS: closing the window quits through `terminate:`, which avoids a crash on Macs with a
  Touch Bar.

## 1.0.0-rc.17 — 2026-12-09

- Video: zero-copy 10-bit plane storage (`PlaneData::Words`) for HEVC and AV1, a fast 1:1
  unscaled unrotated YUV-to-RGBA path, and VCL-slice-only PTS tracking for H.264/HEVC so
  non-picture NALs (AUD/SEI) never consume presentation timestamps.
- Audio: 5.1 surround and HE-AAC (SBR) video soundtracks now play with stereo downmixing
  via the patched `symphonia-codec-aac` instead of playing silently.
- Updater: on Linux, detect how MD View was installed (Flatpak, AppImage, `.deb`, `.rpm`, or
  portable tarball) and select the matching update asset instead of always downloading
  `.AppImage` (which failed with `"This build is not running as an AppImage."` on `.deb`,
  `.rpm`, Flatpak, and tarball installs).

## 1.0.0-rc.16 — 2026-12-08

- Video: seeking works in long Matroska/WebM files whose cue points carry relative
  positions or interleaved tracks. The bundled `matroska-demuxer` parses every
  `CueTrackPositions`, sorts cue points, resolves each cue against its own cluster, seeks
  by track (`seek_track`), and marks `BlockGroup` keyframes from `ReferenceBlock`.
- Video: playback no longer freezes when software decoding falls behind real time (capped
  consecutive late-frame drops with clock re-anchoring), mid-playback decode-error recovery
  searches strictly forward instead of jumping backward in a loop, and rapid seek orders
  are coalesced with generation checks against stale replies.
- Video: smoother playback across all formats (including 4K 10-bit HEVC) via a decoupled
  decode-ahead prefetch thread, off-UI-thread `ColorImage` construction and frame
  coalescing, Rayon row-sliced YUV-to-RGBA conversion with a fast unrotated path,
  downscaling videos wider than 1920 px to at most 1920 px wide (preserving aspect ratio),
  and dev-profile optimization (`opt-level = 3`) for video/audio decoders.
- Video: the multithreaded H.264 decoder's deeper reorder window keeps every packet time, so
  seeking no longer invents a frame at the end of the clip. Repeated pictures with no packet
  time left are dropped instead of shown one frame past the stream.
- Dependencies: updated workspace crates (`hayro` 0.10, `merman` 0.12.2, `re_mp4` 0.6.0,
  `notify` 9.0, `notify-debouncer-full` 0.8, `dirs` 7, `similar` 3) and lockfile, keeping
  `crisol` 1.16.5 and the matched `storytold/egui` + `storytold/winit` pair.
- E2E: title-bar settings/search/window buttons, the segmented View/Editor/Split control,
  and the explorer collapse/refresh buttons follow the window width and current layout.

## 1.0.0-rc.15 — 2026-12-07

- Images: a new zoomable image view, shared by the image tab and the lightbox. SVGs render in
  tiles at the exact screen scale, so they stay sharp at any zoom (up to 6400%) and open in under
  0.1 s even for dense charts. Raster images show their exact pixels at 100%, filtered reductions
  below it, and crisp pixels past 300%.
- Images: zoom follows GNOME Loupe: the wheel steps by 1.3x with a 200 ms animation around the
  pointer, touchpad scrolling and pinches zoom continuously, and the image is sharp as soon as the
  gesture ends.
- Images: the lightbox no longer stays loading at some zoom levels, and scrolling over it no
  longer zooms the image tab behind it. Inline Markdown SVGs render at the display density.
- Editor: files with multi-megabyte lines (for example minified JSON) open and scroll without
  freezing; bracket matching scans a bounded window.
- Explorer and tabs: **Open Containing Folder** for any file, from the explorer, the tab menu,
  and the command palette.
- Session: files and folders opened from outside are added to the restored session instead of
  replacing it.
- macOS: Apple Silicon only. The DMG and zip are `macOS-arm64`; Intel Macs are no longer
  supported, and an Intel Mac on an earlier universal build is not offered the update.
- Security: serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- Updates: when the GitHub API refuses the request (rate limit, 403), the update check falls back
  to the public releases feed.

## 1.0.0-rc.14 — 2026-12-06

- Updates: the update check works out of the box. It reads the project's GitHub releases
  (pre-releases included), so an empty `[updates] manifest_url` no longer reports "no update
  channel".
- Updates: **Settings → About → Update automatically** (on by default) checks once when the app
  opens and downloads and verifies a newer release in the background; the update dialog then
  offers **Install update**. Nothing installs without a click, and with the switch off nothing
  runs on its own.
- Explorer: right-clicking the **External** folder offers **Close all**, which closes its files'
  tabs (tabs with unsaved changes stay open).
- Explorer: the folder name in the header truncates with an ellipsis (full path on hover) instead
  of running under the buttons when the panel is narrow.
- Crisol 1.16.5 (settings tab labels aligned; wasmtime security fix).

## 1.0.0-rc.13 — 2026-12-04

- Release candidate for 1.0.0; it validates the new release workflow. Settings, session, CLI, file associations, theme IDs, and the update feed
  will be stable contracts in 1.0.0.
- macOS: the DMG and zip are universal (arm64 + x86_64).
- Updates: a stable build never receives a beta or release-candidate manifest. Pre-release
  manifests are marked `beta`, and the release workflow only marks pre-release versions as
  GitHub prereleases.
- Distribution: releases are unsigned by policy because the project has no Apple Developer ID or
  Windows Authenticode certificate. `SHA256SUMS`, `sbom.cdx.json`, and the install guide's
  Gatekeeper/SmartScreen notes are the integrity and warning path.
- Release workflow: a preflight job rejects a tag without release notes, a tag that does not
  match the workspace version, or a commit that is not on `main`.
- Includes everything from 1.0.0-rc.8 through 1.0.0-rc.12: pure-Rust video and sound, Mermaid with
  `merman`, the Crisol workbench shell, crisp text and icons, the Windows frame fix, edge
  resizing, Flatpak, the NSIS installer, and the Windows 7 zip.

## 1.0.0-rc.12 — 2026-12-01

- Windows: a restored window no longer shows black bands on the top and left with the whole UI
  shifted right and down. Crisol's `start_window_frame` drops the invisible resize border (the
  fix that resolved the same bug in Graf).
- The window resizes from all four edges and corners on Windows, Linux, and macOS, with a wider
  grab band and the resize cursor on hover (Crisol `handle_window_edges`).
- Releases add a Flatpak bundle, an NSIS installer (`-setup.exe`) next to the MSI and the
  portable zip, and a best-effort Windows 7 zip (video plays
  without sound there: the audio backend needs Windows 8). Vendored arboard, rfd and dirs-sys
  avoid the Windows 8 imports, as in Graf. The Windows 7 build only offers the Windows 7
  package as an update, never the Windows 10 MSI.

## 1.0.0-rc.11 — 2026-12-01

- Text stays crisp at fractional zooms (80%, 110%, 130%) and desktop scale factors such as 1.25:
  egui's sub-pixel glyph binning is off and hinting is on, so glyphs land on whole device pixels.
- Icons no longer look blurry or pixelated at any zoom. UI and Material icons are rasterized at
  their exact on-screen pixel size (no fixed 32 px source and no 16 px floor), and every textured
  quad is snapped onto the device-pixel grid at the end of each frame.
- Zoom in and out move in exact 10% steps; the stored zoom is rounded on load.
- Crisol 1.16.1: the explorer tree, tab strip, title bar, and menu icons use the same exact-size,
  pixel-aligned rendering.

## 1.0.0-rc.10 — 2026-11-30

- The application shell uses Crisol: workbench layout, title bar and menus, tab strip, status
  bar, explorer tree, command palette and Quick Open, settings, keyboard menu, search popover,
  about/close/loading dialogs, conflict banners, diff, update dialog, and lightbox. MD View keeps
  its editor, Markdown renderer, table grid, math editor, and viewers; every crate imports egui
  and eframe through `crisol::egui` and `crisol::eframe`.
- The Markdown preview virtualizes medium documents instead of measuring every block on the first
  frame, and caches table column widths and row heights, list item heights, and code-block galleys.
  A 635-line audit document with a Mermaid diagram opens in under a second instead of several
  seconds, renders at a ~5 ms median frame time, and keeps scrolling near 120 Hz for the cached
  content.
- The title bar uses the full window width with exact 5 pt content margins on the left and
  right; the logo starts at x = 5 and the window controls end at width - 5. The File/Edit/View/
  Go/Help dropdowns now use a 200 pt width, about one third of the previous
  ~600 pt popup. Menu icons keep the normal 14 pt workbench size; labels and shortcuts stay on
  one row.
- Window controls use full-height 46 pt cells with no overlap, and the tab strip, document
  content, and status bar keep the same exact 5 pt side margins as the title bar.
- Opening a file through the desktop while MD View is already running now restores, focuses, and
  requests attention for the existing window. Linux installs refresh the desktop, MIME, and icon
  caches, use the `mdview` app id/startup class, and Windows shortcuts get the application icon.
- `simplecss` and `usvg` warnings from the SVG rasterizer are filtered at the logger. MD View
  animates CSS keyframes itself, and the Mermaid pipeline emits valid constructs that the
  rasterizer skips.

## 1.0.0-rc.9 — 2026-11-20

- The editor's scrollbars stay visible at rest and are wide enough to grab. The theme's floating
  bars hid their handle unless the pointer was over the text, so a long line in Edit mode (most
  visibly in Markdown files, under the formatting bar) showed no horizontal scrollbar at all.
- Mermaid diagrams render with `merman`, a Rust port of Mermaid's parsers, dagre layout, themes,
  and SVG, instead of `mermaid-rs-renderer`. Complex diagrams lay out as they do on GitHub:
  nested subgraphs, composite states, and sequence fragments (`alt`, `loop`, `par`, notes) no
  longer overlap. Light mode uses Mermaid's default theme and dark mode its dark theme; labels
  are measured with the face that draws them, and tall diagrams keep their natural size up to
  4,096 px.
- An idle window no longer redraws twice a second to watch open files for outside changes. The
  workspace watcher wakes the window after each batch of events, and a background thread stats
  files opened from outside the workspace and wakes it only when one changed.

## 1.0.0-rc.8 — 2026-11-18

- Video plays in-process with pure-Rust decoders and nothing to install: no FFmpeg, no codec
  library, no helper process. Containers: MP4/MOV/3GP, MKV/WebM, AVI (with OpenDML), MPEG
  transport and program streams (TS, M2TS, MTS, MPG, VOB), and FLV. Video: H.264, HEVC, AV1,
  VP8, VP9, MPEG-1, MPEG-2, MPEG-4 Part 2 (Xvid, DivX 4+), H.263, and Motion JPEG. Sound: AAC,
  MP3 (and MP1/MP2), Opus, Vorbis, FLAC, AC-3, and PCM, resampled to the output device and
  played by cpal. Frames are converted, scaled, and rotated to RGBA at the view's size. Windows
  Media (WMV/ASF) and Ogg video (OGV) show a clear "not supported" message instead of playing.
  Building on Linux needs the ALSA development files (`libasound2-dev`).
- The roadmap lists the video and sound work planned from 1.2.0 (OGV/Theora, DivX 3, WMV/VC-1,
  more sound codecs, subtitles, track selection, HDR).
- The trailer has a new Watch chapter recorded with the video, PDF, and CSV viewers.

## 1.0.0-rc.7 — 2026-11-18

- The editor no longer shows a horizontal scrollbar when every line fits; it appears only when a
  line is wider than the view, and never with soft wrap. The text area no longer overflows by
  the vertical scrollbar's width.
- The LinkedIn promo film no longer draws outlines and tags over the screen.

## 1.0.0-rc.6 — 2026-11-18

- The formula editor's source hover now highlights a whole `\frac` (numerator, bar, and
  denominator) when the pointer is on the command, instead of nothing.
- `examples/v1-workspace/media` has sample files for every new viewer: one still image per
  format, animated GIF/WebP/APNG and SVG samples, a six-page PDF, four videos, and five
  delimited tables, with a checklist in its `README.md`. Tests open each one through the real
  loaders, and `scripts/fixtures/make_media.py` rebuilds them.
- Animated SVG covers much more of what icons and loaders use: `animateMotion` along a path or an
  `<mpath>` with `rotate="auto"`, line drawing with `stroke-dashoffset`, `fill="freeze"`, spline
  easing with `keySplines`, colors as `#rgb`, `rgb()`, or names, and in CSS the delay, iteration
  count, direction (`alternate`), fill mode, and timing functions (`ease` by default,
  `cubic-bezier()`, `steps()`), with stroke widths, dashes, and opacities; `px` and `deg` in CSS
  transforms become SVG units. Timing now matches browsers: an element keeps its own value before
  an animation begins and after it ends unless the animation freezes.
- Video files (MP4, MOV, MKV, WebM, AVI, WMV, FLV, MPEG, TS, 3GP, OGV, and more) open in a
  viewer with play/pause (click or Space), a seek bar, ±5 s on the arrow keys, a time counter, and
  mute. Frames are decoded by the system FFmpeg off the UI thread at the view's resolution and
  shown at their presentation time; audio plays through `ffplay` without a window. Without
  FFmpeg the viewer shows how to install it.
- PDF files open in a viewer: continuous pages, fit-width by default, zoom out and in, 100%, and
  previous/next page with a page counter. Pages render off the UI thread with hayro, a pure-Rust
  rasterizer, only near the viewport and at the current zoom, so long documents stay responsive.
  Encrypted PDFs are not supported yet.
- Animated GIF, WebP, and APNG images play in the image viewer and the Markdown preview with
  their own frame delays, under the same play/pause and reduced-motion settings as animated SVG.
  Frames are decoded once (at most 1,000 frames and 256 MiB) and a texture is uploaded only when
  the frame changes.
- More image formats open in the viewer and the preview: ICO/CUR, TGA, Radiance HDR,
  OpenEXR, PNM (PBM/PGM/PPM/PAM), QOI, Farbfeld, and JPEG XL, all with pure-Rust decoders. AVIF and
  HEIC stay unsupported because their decoders need native libraries, and DDS because the `image`
  crate no longer decodes it.
- CSV, TSV, and other delimited files (`.csv`, `.tsv`, `.tab`, `.psv`, `.dsv`, `.ssv`) open in a
  spreadsheet grid. The delimiter (comma, semicolon, tab, or pipe) and CRLF line endings are
  detected. Cells are edited in place by typing, Enter, F2, or a double-click; arrows, Tab, and
  Enter move; copy, cut, and paste exchange tab-separated blocks with Excel, LibreOffice, and
  Google Sheets; the context menu inserts and deletes rows and columns; columns resize by
  dragging their header edge. The grid edits the document's own text with minimal changes, so
  untouched fields keep their bytes and quoting, and saving, undo, external changes, and the
  unsaved-changes prompt work as for any file. Edit mode shows the text and Split shows both.

## 1.0.0-rc.5 — 2026-11-17

- Markdown documents get a formula editor. The formatting bar adds an equation gallery (Σ) with
  common formulas in the style of Word's built-in equations: insert one as a display formula with
  a click, or open it in the editor first. The second button (√x), `Alt+=`, the command palette,
  and the Edit menu open the formula editor on the formula at the cursor or for a new one. The
  dialog pairs a LaTeX source editor (the document editor widget, with highlighting and undo)
  with a live RaTeX preview, a categorized template palette whose `\square` placeholders are
  filled in order with Tab, an inline/display switch, and `Ctrl/Cmd+Enter` to confirm. Palette
  and gallery formulas share one type size and are rasterized at their display size, so they
  are sharp and compare as they will in the formula; the palette keeps one height for every
  category.
- Hovering any part of the formula source highlights, in the theme accent, the part of the
  formula it draws, and underlines the matching source, so readers who do not know LaTeX can see
  which command makes which symbol. Coloring never changes the formula's shape: a wrap form is
  used only when the colored formula lays out exactly like the original, so an optional root
  index stays an index, operator limits stay above and below, and binary operators keep their
  spacing.
- Double-clicking a formula in the editor or the preview opens it for editing, and the preview's
  context menu edits ```` ```math ```` fences too; the update replaces the formula in one undo step
  and keeps its delimiters.
- The local gate no longer stops on memory pressure alone while memory is plentiful. Pressure is
  system-wide and also counts stalls caused by the gate's own systemd scope reaching `MemoryHigh`;
  it now stops below 2 GiB available, or at 20% full pressure with less than 6 GiB available.
  The documented scope for `cargo xtask ci` is raised to `MemoryHigh=12G` /
  `MemoryMax=16G`.

## 1.0.0-rc.4 — 2026-11-17

- Copy, cut, and paste now use the operating system clipboard. The app built eframe with
  `default-features = false` but without its `clipboard` feature, so egui silently replaced the
  OS clipboard with an in-process simulation: copied text was invisible to other applications,
  and text copied elsewhere never reached a paste. Copying from the editor and the preview's code
  block button, cutting, and pasting now work across applications on X11 and Wayland. A build
  check guards the feature, and the E2E run reads the copy through a separate X11 client and
  pastes text owned by another client.
- The local gate protects the desktop from memory exhaustion. `cargo xtask ci` refuses to start
  with less than 4 GiB available, sizes Cargo's parallel jobs from the available memory, and stops
  a step when available memory drops below 2 GiB or full memory pressure reaches 20%. Each step
  runs in its own process group, so stopping it also stops its rustc and linker children. The E2E
  run raises its start and runtime memory floors and documents running the gate in a separate
  systemd scope.

## 1.0.0-rc.3 — 2026-11-16

1.0.0-rc.2 was prepared but not published; its changes are listed at the end of this section.

- Markdown files get a formatting bar above the editor (Editor and Split modes), modelled on
  GitHub's toolbar: a heading menu (H1–H6 and normal text), bold, italic, underline
  (`<ins>`, which GitHub shows underlined), quote, code, link, a Word-style table picker (choose
  columns × rows on a grid with the mouse or arrow keys), and bulleted, numbered, and task lists.
  Buttons toggle, show the formats under the cursor as pressed, combine, and apply to every
  selected line; each action is one undo step. `Ctrl/Cmd+B/I/U/K` format text in a focused
  Markdown editor (`Ctrl/Cmd+B` still toggles the sidebar elsewhere), and the command palette
  lists every action as **Format: …**.
- Markdown lists continue on Enter: numbers increase and later items are renumbered, new tasks
  start unchecked, and Enter on an empty item leaves the list (a nested item first moves up to
  its parent's level). Tab nests an empty item; Shift+Tab moves an item up a level.
- In Markdown tables, Tab and Shift+Tab move between cells and select their text, Tab in the last
  cell adds a row, and each Tab realigns the columns.
- The preview underlines `<ins>` and `<u>` text.
- Enter and Space no longer move the cursor to the mouse pointer. egui reports both keys as a
  click on the focused editor, and the editor treated that click as a pointer click: Enter split
  the line wherever the mouse rested and every typed space jumped there too. Only real pointer
  clicks move the cursor now.
- Typing no longer scrolls the editor. Revealing the cursor centred its line on every keystroke
  (and scrolled horizontally to the middle of long lines); the view now moves only when the
  cursor leaves it, by the smallest amount with a row of context, in the same frame.
- Soft-wrapped rows no longer repeat the end of the previous row, and continuation rows, the
  cursor, the selection, and search matches line up with the text. The editor measures the
  character advance from laid-out text and paints each wrapped row on its own.
- The cursor is visible on every column with soft wrap off (it was only drawn at column 0), and
  tabs are painted to their tab stops, so the cursor no longer drifts after a tab.
- Syntax highlighting refreshes from the first edited line. Undo, replace all, and Enter in the
  middle of a line could leave visible lines showing their old text.
- Tab and Shift+Tab indent and dedent instead of moving keyboard focus out of the editor. A
  block shift is one undo step, ignores a final line selected only at column 0, and Shift+Tab
  without a selection dedents the cursor line.
- Up and Down keep the preferred column, never cross into the next line from a short line, and
  move by wrapped rows. Page Up/Down move one viewport. Home toggles between the first
  non-blank character and the line start. Undo and redo put the cursor at the change.
- Quotes are not auto-paired after a word character (`don't`), and brackets are not auto-closed
  in front of a word. Enter between `{}`/`[]`/`()` opens an indented block, and Enter on an
  indentation-only line leaves no trailing whitespace. Backspace in leading spaces removes one
  indentation level; Ctrl+Backspace and Ctrl+Delete delete by word, and Ctrl+arrows cross
  punctuation instead of stopping at it.
- The editor reports the indentation step (4 for nested four-space code, not 8) and has an
  accessible name on every frame.
- The E2E run stops every process it started on any exit, including Ctrl+C and SIGTERM, escalates
  to SIGKILL, and reaps processes left by a run that was killed outright. A memory watchdog
  fails the run when the app exceeds 1 GiB resident or the machine runs low on memory.
- Soft wrap breaks rows after whole words (a word longer than the row breaks at the edge),
  instead of cutting words at a fixed column.
- Chinese, Japanese, and Korean text is drawn with an installed system CJK font (Noto Sans CJK,
  Source Han, Microsoft YaHei, Yu Gothic, PingFang, …) instead of empty boxes, in the editor,
  the preview, and the shell. In the editor, wide characters take two cells of the monospace
  grid, so the cursor, selection, and wrapping stay aligned after them.
- Enter in the find field moves to the next match and keeps focus there (it did nothing, and a
  second Enter could reach the document), Enter in the replace field replaces and moves on, and
  Enter in Go to Line jumps. Enter and Escape in the search popover work the same way. A
  single-line field gives up focus on Enter, so checking only for focus never saw the key.
- Dragging to select starts where the mouse button went down. Without a click first, the
  selection ran from the previous cursor position.
- Find: `^` and `$` match at every line in regex mode, patterns that can match empty text (`a*`)
  no longer trap Next on the cursor, and Replace/Replace All expand `$1` and `${name}` groups in
  regex mode (Replace All stays one undo step).
- Typing in large files is fast again: each edit re-measured every line (about 55 ms per key in a
  210,000-line file in a release build, far more in debug), so keys queued up and Ctrl+S could
  save before the last characters arrived. The document now keeps a journal of line edits and
  the editor re-measures only the touched lines (under 1 ms per key); full re-measures walk the
  rope once instead of looking up every line.
- The find panel no longer shifts while typing. Its row was wider than the panel, so the panel
  was pushed left by a different amount whenever the result count changed.
- The tab strip scrolls to the active tab when it changes (opening a file, Quick Open, the
  explorer, Ctrl+Tab); a new tab could be active but hidden past the right edge. Long tab names
  end in "…" inside their tab instead of running under the close button and the next tab, and
  tabs have accessible names for screen readers.
- Explorer context menus are compact (they stretched across the editor) and use the same
  folder icon for **Reveal** on files and folders.
- Explorer keyboard navigation works: after clicking a row, the arrow keys, Enter, and F2 act on
  the tree. The tree never kept focus, so the keys did nothing. It no longer repaints every frame
  while focused, keeps the selection unless a key moves it, and scrolls a moved selection into
  view without recentring.
- Explorer: files and folders at the same depth align, the open-document marker uses the focus
  accent inside the row, icons that are still loading keep their slot, and the tree is no longer
  cloned on every frame.
- Split sync now lands exactly: the follow tolerance is 0.001 points (was 0.05), since targets
  are stored exactly and the editor maximum matches egui's sizes. The E2E split-zoom stage and
  frame tests require a lock error of at most 0.005 points; every settle in the E2E run reports
  0.00.
- Split view clamps the editor to the real end of its content. With scroll-beyond-last-line on,
  the editor could scroll its last row to the top and leave the pane blank while the preview
  still showed the end of the document; zooming or resizing at the end now re-pins the leader
  to the new end instead of letting both panes fall short. An explicit jump such as Ctrl+Home
  resets the end pin, so it is not pulled back to the end.
- Entering Editor or Split mode, activating a tab, and closing find or go-to-line now give the
  editor keyboard focus. Arrow keys, typing, and copy/paste work immediately without clicking
  the text pane first.
- Added **Insert LaTeX Block** to the Edit menu, command palette, keyboard menu, and
  `Ctrl/Cmd+Shift+M`. It inserts a display-math block on its own lines and puts the cursor
  inside it.
- The editor keeps both scrollbars allocated. A transient horizontal bar changed the inner
  height by a few points and made the maximum scroll offset oscillate at the end of the
  document; the end is now stable in Edit and Split.
- Alt menu and conflict shortcuts no longer leak their letter into a focused editor. After
  `Alt+R` reloaded a conflicted file, the editor could receive the text event for `r` and
  mark the reloaded document dirty again; the same applied to `Alt+F/E/V/G/H` menu keys.

## 1.0.0-rc.1 — 2026-11-16

- Fixed the split-view flicker at the end of the document. The follower pane was sent scroll
  targets past its maximum; egui paints such an offset for one frame and then clamps it, so the
  opposite pane jumped and snapped back. Follower targets are now clamped to the scrollable range
  and never re-sent once reached.
- Replaced the line-based split synchronization with a continuous, monotonic, invertible map
  between editor and preview offsets. Both panes now reach their ends on the same frame instead
  of one pane jumping when the other hits its end, and either pane can lead without drift.
- The follower stays locked to the last pane the user scrolled across re-layouts (zoom, split
  resize, soft wrap, late media), and an edit makes the editor lead, so typing never moves the
  editor under the cursor.
- Fixed the preview flicker when zooming or resizing at the end of a document: re-layout,
  pending-line, and anchor targets are clamped to the layout just painted, and a preview that
  was at its end stays at the new end. Pressing End at the end now completes the request
  without a scroll rewrite.
- A pass that paints the editor or preview past its scroll end (egui lays out with the previous
  offset, so a zoom that shrinks the content did this) is now discarded with `request_discard`
  and repainted in range before it is shown. A re-layout that moves the preview anchor, and a
  follower re-lock without user input, discard their pass too, so the first frame after a zoom
  already shows both panes aligned. The app allows three passes per frame for these cases;
  frames without a discard still run one pass.
- Tightened the split follow tolerance from 0.5 to 0.05 points, so the follower lands on its
  target (for example exactly at its end) instead of stopping up to half a point short. The
  editor's maximum offset now comes from egui's pixel-rounded sizes, so a target at the end is
  stored exactly and never re-sent in a loop.
- Added counters of frames shown past the scroll end (`overshoot_paints`), logged in
  split view as `split overshoot`, and a `split settled` diagnostic with the lock error. A new
  E2E stage zooms to 1.3 (stacked split) and 0.9 (side by side), scrolls each pane to the end,
  and asserts both ends, a lock error within 0.05 points, and zero overshoot paints. Updated the
  stale render-pass link coordinate in the E2E script.

## 1.0.0-rc.0 — 2026-11-15

- Published the first public release candidate with a VitePress documentation site and a
  tag-driven GitHub release workflow that builds Linux packages, macOS app/DMG, and Windows
  MSI/zip assets and publishes checksums and the update manifest.
- The workspace explorer now follows the active tab: selecting a tab expands its parent folders,
  scrolls the file into view, and marks the row with the active accent. Documents opened from
  outside the workspace appear in a fixed **External files** folder at the end of the tree; the
  folder cannot be renamed, deleted, or used as a create target, its files can only be renamed,
  and an external tab is marked in the same folder. Renaming an image tab now updates the viewer's
  backing path as well.
- Switched syntax highlighting to syntect's Oniguruma engine with two-face's matching
  syntax dumps. The first highlight of a cold language dropped from about 2.8 s to 33 ms in a
  debug build and from 254 ms to 18 ms in release for TypeScript, removing the freeze when
  switching from a Markdown document to another file type. The editor and preview color
  snapshots are unchanged.
- The search popover grows its result list with the window (up to 720 points) and keeps a
  compact empty state, so long document or workspace result sets are scrollable instead of
  being clipped to the first row.
- Reworked the preview layout to follow GitHub's Markdown body: 1em block spacing, 1.5 line
  height, GitHub heading ratios with a rule under h1/h2, quotes with a left bar and muted
  text, colored GFM alerts with icons, borderless code blocks with a hover Copy button,
  content-width tables with full cell borders and zebra rows, thick horizontal rules,
  links without underlines, and raised footnote references.
- List markers now sit on the measured center of the first text row: bullets change shape by
  depth (disc, circle, square), ordered markers use decimal, lower-roman, and lower-alpha, and
  numbers share the text baseline.
- Bundled Noto Sans v2.015 (GitHub's Linux font, SIL OFL 1.1) for preview text, so bold,
  italic, and semibold headings and table headers use real weights. Inline code is a padded,
  rounded chip at 85% of the body, and inline formulas sit on the text baseline.
- GFM alerts draw GitHub's Octicons. Footnotes are numbered in reference order with a top
  border, as on GitHub. Default code size is now 12 pt and table size 14 pt, matching
  GitHub's 85% code and body-size tables. The layout is compared against GitHub's own
  render (see `docs/github-parity.md`).
- Formulas scale by font size instead of being squeezed into a fixed box, so fractions,
  integrals, and matrices keep their full size. The scale is calibrated to GitHub's MathJax
  output. Inline math uses TeX text style.
- Compared the repository's own README and docs with GitHub's render and fixed what
  differed: tight list items starting with code, emphasis, or a link no longer split or
  lose their style; linked code keeps its chip; lines wrap like a browser (trailing spaces
  hang, code breaks after hyphens and keeps glued punctuation); wide tables use the
  browser's automatic column layout with centered headers and vertically centered cells;
  headings keep inline code; HTML tables render as grids. All four documents now break
  every line where GitHub does.
- Rendered raw HTML the way GitHub's sanitizer does instead of showing the source:
  comments and scripts disappear; `align` centers or right-aligns paragraphs and headings;
  `<img>` honors `width`/`height`; `<a>`, `<b>`, `<i>`, `<code>`, `<br>`, `<hr>`, `<ul>`
  work; `<details>`/`<summary>` collapse, including Markdown between the HTML blocks; and
  `<div>` has no bottom margin. Inline images show at their natural size on the text
  baseline (`max-width: 100%`), linked images follow their link, and footnotes are
  collected at the end of the document.
- Code blocks and the editor use GitHub's Primer prettylights syntax colors.
- Fixed task markers in loose lists (they were dropped) and record list looseness, so
  loose items get GitHub's paragraph spacing. Added GitHub's purple `done` color for
  Important alerts in every theme, `<kbd>` keys, raised and lowered `<sub>`/`<sup>`, code
  chips in table cells, GitHub's task-item geometry, display math at its TeX box height,
  and a DejaVu Sans arrow subset so the footnote `↩` is a real glyph. A full-element parity
  fixture is compared with GitHub band by band (see `docs/github-parity.md`).
- Calibrated block spacing at GitHub's 16 px scale: alert titles use line height 1, code
  blocks 1em padding, table cells 0.375em x 0.8125em with collapsed 1 px borders, footnotes
  0.75em, and lines with inline code are 0.125em taller, as in GitHub's CSS. Every section of
  the parity document is within 1 px of GitHub.
- Task boxes look like GitHub's disabled Markdown checkboxes, footnotes end with a `↩`
  back link that scrolls to the reference, and nested lists have no extra top margin.
- Replaced the three Reading width presets with a 5–40% margin slider and added an
  **Equations** size setting for inline and display math.
- Updated split scrolling to interpolate within multi-line blocks in both directions, so the
  editor and preview stay on the same source position instead of snapping to block tops.
- Replaced the View/Editor/Split text segments with eye, pencil, and split icons.
- Centered list bullets, ordered numbers, and task boxes on the first text line,
  accounting for the taller row produced by inline code and math.
- Moved search to a command-palette-style panel anchored at the top center.
- Restored the back/forward history buttons and the selected document name in the title bar.
- Added 2 px more padding around the File/Edit/View/Go/Help menu labels.
- Made the preview end-stick tolerance account for media that finishes measuring after a
  scroll.
- Right-aligned the Settings section buttons and made the margin slider rail visible with an
  accent fill.
- Made split-end synchronization idempotent: once both panes are at the end, continued editor
  wheel input no longer re-sends a programmatic preview scroll.
- Warm every media request before the first preview layout and reserve intrinsic image, SVG,
  math, and Mermaid boxes, so loading a texture cannot reflow the document or flicker while the
  reader is at the end. Added exhaustive plan, no-op end-request, wrap, media, and E2E hold
  tests.


## 0.14.0 — Pre-1.0 review resolution

- Removed the activity rail and moved the workbench controls into the title bar: back/forward
  history, document/workspace search, sidebar, palette, settings, and window controls.
- Added a floating document/workspace search popover on a cancellable worker, highlighting
  matches in the reading view and activating results at the source line.
- Added the View/Editor/Split segmented control with disabled modes for images and code files,
  replacing the duplicate sidebar and split toggle buttons.
- Redesigned find/replace as a floating overlay with icon toggles, match counts, and a
  collapsible replace row.
- Stabilized editor and preview scroll ends: fixed-height content independent of transient
  scrollbars, sticky bottom, width/media-aware estimates, and scroll-beyond-last-line.
- Added editor typography controls (font size, line height), indent guides, whitespace rendering,
  current-line emphasis, matching gutter background, and overlay scrollbar clearance.
- Added image zoom, pan, fit, actual-size, and a toolbar; the lightbox gained the same controls.
- Added icon-size tokens, device-pixel-ratio Material icons, context-menu icons and destructive
  styling, tab alignment, missing-file styling, and settings-dialog polish.
- Scaled math to the reading typography, enforced a legible Mermaid minimum with horizontal
  scroll and a matching background, moved image captions below images, and tightened task rows.
- Added licenses, `deny.toml`, `cargo xtask ci`, hosted CI, release-check dependency pin checks,
  a disk-backed test note, and split `commands`, `document_ops`, and `media_runtime` into
  responsibility-based submodules.
- Added scroll-end, media-heavy preview, history, search, editor-style, 1x/2x golden-image,
  Spanish/pseudo-locale, dark-theme, lightbox, conflict, and segmented-mode coverage.


## 0.13.0 — Reading typography, aligned lists, and viewer plugins

- Added a **Reading** settings tab with three width presets (Comfortable, Compact, Full width)
  and independent point sizes for body text, headings, code, and tables.
- Reduced scrollbar width from 10 px to a 6 px active handle with a 3 px dormant line.
- Kept the tab close button visible while the pointer is anywhere over the tab; it no longer
  fades out when the pointer moves onto the button.
- Vertically centered bullets, ordered numbers, and task checkboxes on the first line of each
  list item instead of aligning them to the top of the block.
- Disabled ScrollArea animation for programmatic split-sync targets and added sync diagnostics,
  removing the end-of-document overshoot and flicker.
- Introduced the read-only viewer plugin API: `ViewerPlugin`, `ViewerInstance`, `ViewerContext`,
  and a priority registry. The image viewer is now the built-in image plugin.
- Added `docs/plugins.md`, the custom-typography snapshot, and E2E coverage for all reading
  presets and the body-size stepper.


## 0.12.0 — Cursor-style workbench, image documents, and compact reading

- Moved the explorer directly under the menu bar. The folder tree and activity rail now occupy
  the full workbench height, and the document tabs belong to the editor column only, matching
  VS Code/Cursor.
- Reworked the tab strip for that model: raised chrome surface, active tab merging with the
  editor background, muted inactive labels, 34 px height, and 16 px file icons.
- Increased activity-rail icons to 24 px, explorer action icons to 16 px, and tree chevrons to
  14 px while keeping 21 px tree rows.
- Opening PNG, JPEG, GIF, WebP, BMP, TIFF, or SVG files now shows a dedicated image viewer
  instead of decoding the file as text. The viewer fits the pane, keeps SVG animation, opens
  the lightbox on click, and reports the format in the status bar.
- Added the Appearance setting **Compact reading margins** to widen Markdown previews and trim
  their top and bottom spacing.
- Added compact-preview, image-document, and settings coverage to the automated snapshots and
  E2E for the new explorer/tab layout.


## 0.11.3 — Tab wheel feel, LaTeX sizing, and table links

- Tab strips now consume raw wheel events at 40 px per notch instead of replaying egui's
  smoothed scroll delta, so one notch moves one controlled step and the strip no longer
  overshoots to the end after the wheel stops.
- Inline LaTeX keeps ordinary formulas close to the text height while giving fractions,
  integrals, and sums the extra height they need; display formulas are centered and rendered
  at full readable size.
- Links inside table cells are now clickable, with a pointing-hand cursor and destination
  tooltip, including local workspace documents.
- Added a table link to `showcase.md` and the E2E, which opens `docs/guide.md` from the table.
- Verified the final release E2E with zero frames over the 8.33 ms budget.


## 0.11.2 — Nested folders, GitHub-style code, and the pre-1.0 workspace

- Fixed the remaining nested-folder collapse: any watcher refresh of a parent directory now
  records and re-applies every expanded descendant, not only root-level folders.
- Added `examples/v1-workspace`, five folders nested one inside the next with alternating
  Markdown, JSON, shell, CSV, Python, TSX, Rust, PNG, SVG, and Mermaid files, plus a full
  render matrix in `showcase.md`.
- Added `docs/feature-matrix.md` with per-feature implementation and automated evidence.
- Reworked code blocks: 19 px line height, a separated header with language and copy, no
  trailing blank line, horizontal scroll for long lines, and visible inline-code chips.
- Increased LaTeX inline sizing and restored full-size display formulas.
- Extended the release E2E with five-level expansion, a watcher refresh, the fifth-level file
  open, and a robust edit/save handshake.


## 0.11.1 — Table, list, tree, and tab-scroll fixes

- Rebuilt table rendering with measured, weighted columns that fill the reading width, header
  surfaces, zebra rows, separators, and wrapped cell text.
- Fixed tight GFM lists: inline code and surrounding text stay in one paragraph, so long
  checklist lines no longer break into one fragment per line.
- Constrained list content to the full available reading width; aligned task checkboxes with
  the first text line and made them square.
- Reduced explorer row height by 2 px, disabled text-selection cursors over tree rows, and kept
  nested folder expansion across root refreshes.
- Added horizontal mouse-wheel scrolling to the open-tab strip.
- Extended the E2E with tab scrolling, long checklist content, and release frame-budget checks.


## 0.11.0 — Workbench parity, diagnostics, and full E2E

- Matched the reference workbench layout: title bar menus, activity rail, document tabs,
  explorer only when a folder is loaded, and a settings modal with Appearance, Editor,
  Explorer, Media, and About tabs.
- Added compact, homogeneous context menus with 12 px labels and tight spacing; animated
  document tabs and settings tabs with hover and selection transitions.
- Introduced shared controls: vertically centered text fields, consistent 30 px primary and
  secondary buttons, and numeric fields with up/down arrows.
- Fixed the explorer: rows are clickable, opening a folder reveals the panel and keeps it open,
  root refreshes preserve expansion, collapse-all works, and changes request a repaint.
- Quick Open now searches the workspace file index, not only open and recent files.
- Rendered GFM task lists with drawn checkboxes, improved table column spacing, and kept
  LaTeX, Mermaid, local/remote PNG and SVG, and HTTP media covered by the E2E.
- Added `cargo xtask e2e`: an Xvfb-driven button-by-button test for menus, settings, prompts,
  explorer operations, tabs, find/replace/goto, split scrolling, all renderers, and shutdown.
- Added rotating diagnostics: UTC log lines for every command, file open/save timings, workspace
  indexing, media loads, errors, and 120 Hz frame metrics, capped at 1 MiB total.
- About now reports diagnostic log usage and opens the log folder.


## 0.10.1 — 120 Hz frame budget and large-file scrolling

- Added CPU frame-time instrumentation to the editor, preview, and full application, with a rolling 120-frame p50/p95/max/over-budget log.
- Added `cargo xtask perf` and a release 120 Hz benchmark with a strict 8.33 ms combined p95 gate.
- Disabled expensive editor syntax highlighting above 2,000 lines or 1 MB; the visible preview still highlights code fences.
- Fixed the source-map gap fallback that made preview scrolling jump to the end of large documents.
- Documented the measurement method and results in `docs/performance.md`.


## 0.10.0 — Minimalist workspace and virtualized preview

- Replaced the text menu bar with a compact icon header: direct sidebar, open-folder, save, Edit/Reading/Split, search, command-palette, and settings actions plus a single hamburger menu.
- Added a VS Code Material Icon Theme file tree: the upstream manifest, full SVG catalog (including open-folder variants), light-theme overrides, exact file/extension/folder resolution, and cached textures.
- Added workspace toolbar icons and a consistent 16 px icon rhythm in the sidebar.
- Virtualized the Markdown preview by block with cached measured heights and estimated offscreen heights; the source map still covers every block for scroll synchronization.
- Kept split scroll synchronization stable across bidirectional wheel scrolling and 120-event stress runs; fixed the gap fallback that sent the editor to the end.
- Fixed shifted shortcut precedence (`Ctrl+Shift+E`, `Ctrl+Shift+S`, `Ctrl+Shift+O`, `Ctrl+Shift+Tab`) and replaced the panel split with a draggable 50/50 split.
- Added header, sidebar, and virtualization regression snapshots/tests; documented icons in `docs/icons.md`.

## 0.9.0 — Distribution, associations, and updates

- Added `cargo xtask package`: release build, portable tarball, Debian package, RPM, AppDir, optional AppImage, multi-size PNG/ICO/ICNS icons, SHA-256SUMS, CycloneDX SBOM, and an update manifest.
- Added `cargo xtask release-check` and `cargo xtask icons`; the release check validates every manifest asset and packaging input.
- Added Linux desktop, MIME, AppStream, hicolor icon trees, and package maintainer hooks.
- Added WiX v4 per-user MSI sources, macOS `Info.plist`/entitlements/DMG script, and a Flatpak manifest with portal-based permissions.
- Added Markdown file associations for `.md`/`.markdown` across the three packaging families; `.txt` remains opt-in.
- Added manual update checking: manifest fetch, version comparison, platform asset selection, timeout/limit bounds, SHA-256 verification, download cache, prompt, and installation.
- Added update installation paths: atomic AppImage self-replace, `pkexec dpkg`/`rpm`, Flatpak update routing, MSI/DMG launchers, and a detached restart waiter.
- Added install-plan and AppImage replacement tests; dirty documents block installation until saved.
- Documented the local packaging matrix, signing requirements, associations, install/uninstall, and update flow in `docs/release.md`.
- Generated AppImage, Debian, RPM, portable tarball, icons, SBOM, checksums, and update manifest locally; `release-check` passes against all four assets.

## 0.8.0 — Themes, polished UI, and accessibility

- Added nine stable theme variants across GitHub, Dracula, and One Dark Pro, with complete color tokens, legacy ID migration, and follow-system family switching.
- Added WCAG 2.2 contrast gates for every variant and regenerated the visual snapshots for the new palette.
- Added a settings window for theme, text scale, language, editor behavior, media policy, animations, and reduced motion.
- Added command palette (`Cmd+Shift+P`), quick open (`Cmd+P`), settings (`Cmd+,`), and 80–200% text scaling shortcuts.
- Added a centered 70–80-character reading column, improved table sizing, 28-point controls, focus strokes, and consistent radii.
- Added the pseudo-locale, completed the Spanish UI catalog for shell strings, and localized all settings and palette labels.
- Added settings and palette snapshots plus three theme reference snapshots.
- Documented the theme, accessibility, and UI contracts in `docs/themes.md`.

## 0.7.0 — Animated SVG and hardening

- Added a bounded SMIL and CSS animation engine for SVG: `animate`, `animateTransform`, `set`, `@keyframes`, keyTimes, linear/discrete interpolation, repeat, and begin delays.
- Added 30 fps animated-SVG playback with play/pause, reduced motion, offscreen pause, and generation-based cancellation on tab close.
- Added an “Animated”/“Animation not fully supported” badge and static-first fallback for unsupported motion features.
- Added shared syntax highlighting so opening and closing tabs no longer rebuilds the syntax and theme sets.
- Added depth-limited Markdown parsing: nesting beyond 64 levels is flattened instead of overflowing the stack.
- Added fuzz-style random and hostile corpus tests for Markdown, SVG, LaTeX, and Mermaid.
- Added a 50 MB / >100k-line editor test, a 100 open/close cycle test, and large-file preview refusal with a notice.
- Added `docs/animation.md` with the supported subset and verification matrix.

## 0.6.0 — Images, SVG, math, and Mermaid

- Added `mdview-media`: bounded local/remote image loading, disk caching with ETag revalidation, image decoding with size limits, static SVG parsing/rasterization, RaTeX math rendering, and native Mermaid rendering.
- Added a background media worker with a 16 MB stack, generation-based cancellation, and a 64 MB LRU texture cache.
- Added inline images and image lightbox with 50%/100%/200% zoom; missing media shows an inline reason.
- Added static SVG security checks for scripts, `javascript:`, `foreignObject`, entities, and external resources.
- Added LaTeX inline/display/`math` fence rendering with embedded KaTeX fonts and dark-theme color.
- Added Mermaid fences with fit-to-width rendering, a zoomable lightbox, source fallback, and a 20-diagram Tier A test.
- Added `View → Media` toggles for remote images and private-network hosts; private networks stay blocked by default.
- Added rich-content light/dark snapshots and a 100-formula corpus test.

## 0.5.0 — Split view and synchronized scrolling

- Added a resizable 50/50 split with the editor on the left and the reading view on the right; narrow windows stack the preview below the editor.
- Added per-file split ratios persisted in the session and restored on reopen.
- Added bidirectional block-anchor scroll synchronization with line/fraction interpolation, block preservation across re-renders, and programmatic scroll echo suppression.
- Added a hover-aware rule when both panes scroll in one frame and a `Synchronize scrolling` toggle in the View menu.
- Added editor scroll APIs (`first_visible_line`, `scroll_to_line`, user-scroll reporting) and preview viewport/anchor reporting.
- Added split layout snapshots (horizontal and vertical), editor scroll tests, and a 1,000-frame oscillation test.

## 0.4.0 — Markdown reading view

- Added `mdview-markdown`, a spanned CommonMark 0.31 + GFM AST with tables, task lists, strikethrough, autolinks, footnotes, alerts, hidden front matter, math events, heading anchors, and link classification.
- Added deterministic GitHub-style heading slugs with explicit `{#id}` support and collision suffixes.
- Added `mdview-render`, a token-styled reading view for headings, paragraphs, emphasis, strong, strikethrough, links, lists, task lists, block quotes/alerts, tables, code fences with syntax highlighting and copy, rules, footnotes with backlinks, math placeholders, and safe inline HTML (`br`, `sub`, `sup`, `kbd`, `mark`); other HTML is shown as text or discarded and never executed.
- Added per-tab Edit/Reading presentation modes and automatic reading view for Markdown files.
- Added internal link handling: anchors scroll in place; workspace links resolve with `craft-docpath`, open or activate a tab, and scroll to the heading; external links open in the platform browser.
- Added a block source map with interpolation, re-render anchor preservation, and validation.
- Added editor and preview scroll offsets per mode to the persisted session.
- Added light/dark reading-view snapshots and parser, link, source-map, mode, and session tests.

## 0.1.0 — Native shell foundation

- Added the Cargo workspace and the initial `mdview-*` crate boundaries.
- Added an eframe/egui native shell with a menu bar, status bar, welcome screen, and monospace document editor.
- Added persisted light/dark and language preferences through `craft-settings`.
- Added English/Spanish UI translation through `craft-i18n`.
- Added atomic UTF-8 saves through `craft-atomic`, preserving UTF-8 BOM and LF/CRLF/CR line endings.
- Added native open/save dialogs through `craft-dialogs`.
- Added the unsaved-changes close flow through `craft-quit`.
- Added a command-line interface (`--help`, `--version`, one optional file).
- Added single-instance coordination and file-path forwarding through a local socket.
- Added the first repository checks: formatting, Clippy, tests, and the 500-line file-length limit.

## 0.2.0 — Virtualized code editor

- Replaced the simple text area with a Rope-based, virtualized editor that paints only visible rows.
- Added line numbers, current-line highlighting, cursor and selection rendering, and a monospace gutter.
- Added grouping undo/redo, save points, dirty revisions, and clipboard operations.
- Added syntax highlighting for the curated language set with a lazy per-line cache.
- Added auto-indent, bracket and quote pairing, bracket matching, Tab/Shift+Tab indentation, and soft wrap.
- Added regex find/replace, match highlighting, next/previous navigation, replace-all, and go-to-line.
- Added encoding detection for UTF-8/UTF-16/Windows-1252/ISO-8859-1/Shift_JIS, reopen-with-encoding, BOM preservation, and LF/CRLF/CR/mixed EOL reporting.
- Added tab/space indentation detection and editor use of the detected indent unit.
- Added a 10 MB/200k-line large-file mode, a 100 MB hard limit, background loading with progress and cancellation, and lazy syntax highlighting.
- Preserved per-line mixed line endings on save.
- Added an IME commit smoke test and AccessKit role/value/selection announcements.
- Added cursor line/column, selection count, indentation, language, encoding, EOL, wrap, and large-file status.
- Added local deterministic editor snapshots for light/dark and wrap/no-wrap, plus the remaining macOS/Windows manual checklist.

## 0.3.0 — Workspace, tabs, and real time

- Added document tabs with path deduplication, dirty markers, missing-file markers, close, close-others, close-saved, reorder, `Ctrl+Tab`/`Ctrl+Shift+Tab`, and `Cmd+W`.
- Added a lazy workspace sidebar with folders first, hidden-file and `.gitignore` toggles, selection, expansion, and a user-resizable width.
- Added open-folder, recent workspaces, drag-and-drop, new file, new folder, rename, delete with confirmation, and reveal in the platform file manager.
- Added a debounced `notify` watcher with a polling fallback and workspace tree refresh.
- Added clean-file external reload that preserves the cursor line/column and per-tab scroll offsets.
- Added dirty-file conflict detection, a conflict banner, confirmation dialogs for reload/keep, and a `similar`-based comparison window.
- Added a missing-file state with Save As and keep-editing actions.
- Added session persistence for the workspace, open tabs, active tab, per-file scroll, sidebar state/width, window size, recent files, and recent workspaces.
- Added multi-path command-line and single-instance forwarding.
- Added sidebar, tab-bar, conflict-banner, and conflict-diff snapshots, plus 50k-file lazy-tree and 20-tab session tests.
