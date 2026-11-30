# Release 1.0.0-rc.10

**Release date:** 2026-11-30

MD View 1.0.0-rc.10 is the tenth public release candidate. It is a native Rust desktop editor
with a GitHub-parity Markdown reading view, a virtualized code editor, a workspace explorer, and
a self-contained media renderer. This candidate moves the workbench shell to Crisol, caches the
reading layout, and tightens the title bar and menus.

## Highlights

- **Crisol workbench shell.** The title bar and menus, tab strip, status bar, explorer, command
  palette and Quick Open, settings, keyboard menu, search, dialogs, conflict banners, diff,
  update dialog, and lightbox use Crisol. The editor, Markdown renderer, table grid, math editor,
  and viewers remain MD View components.
- **Faster opening and scrolling.** Medium documents virtualize instead of measuring every block
  on the first frame. Table metrics, list item heights, and code-block galleys are cached, and
  only visible rows are painted. The 635-line security audit with a Mermaid diagram opens in
  under a second instead of several seconds.
- **Cleaner console.** `simplecss` and `usvg` warnings from the SVG rasterizer are filtered;
  MD View animates CSS keyframes itself and the Mermaid pipeline emits constructs the rasterizer
  skips.
- **Tighter chrome.** The title bar reaches both window edges with exact 5 pt content margins.
  The File/Edit/View/Go/Help dropdowns are 200 pt wide instead of the previous ~600 pt popup.

### Included from earlier candidates

- **Mermaid diagrams as on GitHub (rc.9).** `merman` layout and themes, visible editor scrollbars,
  and no idle repaints.
- **Pure-Rust video and sound (rc.8).** MP4, MOV, 3GP, MKV, WebM, AVI, MPEG-TS/PS, and FLV with
  H.264, HEVC, AV1, VP8, VP9, MPEG-1/2/4, H.263, MJPEG, AAC, MP3, Opus, Vorbis, FLAC, AC-3, or PCM.
- **Conditional horizontal scrollbar (rc.7)** and **more viewers (rc.6):** spreadsheet grid, PDF,
  animated GIF/WebP/APNG, JPEG XL, richer animated SVG.
- **Equation gallery and formula editor (rc.5),** **system clipboard (rc.4),** the Markdown
  formatting bar and list/table editing (rc.3), split view with exact synchronization, GitHub
  Markdown parity, Oniguruma highlighting, CJK text, and large files.
- **Unsigned desktop builds.** Linux packages are ready to use. macOS and Windows RC builds are
  unsigned; signing and notarization are the remaining 1.0.0 release-operator steps.

## Downloads

Use the [GitHub release page](https://github.com/jigonzalez930209/md-view-rs/releases/tag/v1.0.0-rc.10)
and verify every file against `SHA256SUMS`.

| Platform | Assets |
|---|---|
| Linux | `.tar.gz`, `.deb`, `.rpm`, `.AppImage` |
| macOS | `.dmg`, `.zip` |
| Windows | `.msi`, `.zip` |

See [Install](/guide/install) for commands and the unsigned-build notes.

## Upgrade and data safety

The app writes documents through an atomic save path, preserves mixed line endings, and blocks
update installation while a tab has unsaved changes. The RC keeps the same settings, session, and
media cache layout as the earlier candidates.

## Full changelog

The repository [CHANGELOG.md](https://github.com/jigonzalez930209/md-view-rs/blob/main/CHANGELOG.md)
contains the complete history, including the 0.14.0 pre-1.0 review, the parity work, and every
snapshot or E2E evidence change.
