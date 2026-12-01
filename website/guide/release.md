# Release 1.0.0-rc.11

**Release date:** 2026-12-01

MD View 1.0.0-rc.11 is the eleventh public release candidate. It is a native Rust desktop editor
with a GitHub-parity Markdown reading view, a virtualized code editor, a workspace explorer, and
a self-contained media renderer. This candidate keeps text and icons crisp at every zoom level.

## Highlights

- **Crisp text and icons at every zoom.** At fractional scales (80%, 110%, 130%, or a 1.25
  desktop factor) text no longer reads blurry and icons no longer look blurry or pixelated on
  Linux. Glyphs land on whole device pixels, and every icon (explorer, tabs, title bar, menus,
  formatting bar) is rasterized at its exact on-screen pixel size and painted on the pixel grid.
- **Stable zoom steps.** Ctrl+= and Ctrl+- move in exact 10% steps instead of drifting.
- **Crisol 1.16.1.** The workbench shell picks up the same pixel-aligned text and icons.

### Included from earlier candidates

- **Crisol workbench shell (rc.10)** with cached reading layout, 5 pt chrome margins, and
  200 pt menus.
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

Use the [GitHub release page](https://github.com/jigonzalez930209/md-view-rs/releases/tag/v1.0.0-rc.11)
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
