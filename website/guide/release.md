# Release 1.0.0-rc.21

**Release date:** 2026-12-24

MD View 1.0.0-rc.21 is the final release candidate before 1.0.0: a native Rust desktop editor with a GitHub-parity
Markdown reading view, a virtualized code editor, a workspace explorer, and a self-contained media
renderer. Settings, session, CLI, file associations, theme IDs, and the update feed become stable
contracts in 1.0.0.

## Highlights

- **Interface redesign (rc.21).** Document outline, Read / Edit / Split written on the mode switch,
  wrapped Markdown, themes in the View menu, a new start page, and search beside the document.
- **Easier everyday use (rc.20).** Editable new documents, save or discard when closing a tab,
  Reopen Closed Tab, a start page with recent files, arrow keys in the command palette, and
  search inside the reading view.
- **Apple Silicon macOS build.** The DMG and zip are arm64; Intel Macs are not supported.
- **No black bands on Windows.** A restored window keeps its frame aligned and the UI in place.
- **Resize from every edge.** All four edges and corners resize the window on Windows, Linux,
  and macOS, with a wider grab band and the resize cursor on hover.
- **More packages.** A Flatpak bundle, an NSIS installer (`-setup.exe`), the MSI and portable zip,
  and a best-effort Windows 7 zip (video without sound there: the audio backend needs Windows 8).
- **Channel-aware updates.** A stable build never receives a beta or release-candidate manifest.

### Included from the release candidates

- **Crisp text and icons at every zoom (rc.11)** and exact 10% zoom steps.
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
- **Unsigned desktop builds.** Linux packages are ready to use. macOS and Windows builds are
  unsigned by policy because the project has no platform certificates; releases publish checksums
  and an SBOM, and the install guide documents the Gatekeeper and SmartScreen warnings.

## Downloads

Use the [GitHub release page](https://github.com/jigonzalez930209/md-view-rs/releases/tag/v1.0.0-rc.21)
and verify every file against `SHA256SUMS`.

| Platform | Assets |
|---|---|
| Linux | `.tar.gz`, `.deb`, `.rpm`, `.AppImage`, `.flatpak` |
| macOS | `MD-View-1.0.0-macOS-arm64.dmg`, `.zip` |
| Windows | `.msi`, `-setup.exe`, `.zip` |
| Windows 7 | `MD-View-1.0.0-windows7-x86_64.zip` |

See [Install](/guide/install) for commands and the unsigned-build notes.

## Upgrade and data safety

The app writes documents through an atomic save path, preserves mixed line endings, and blocks
update installation while a tab has unsaved changes. Settings, session, and media cache from the
earlier release candidates carry over without migration.

## Full changelog

The repository [CHANGELOG.md](https://github.com/jigonzalez930209/md-view-rs/blob/main/CHANGELOG.md)
contains the complete history, including the 0.14.0 pre-1.0 review, the parity work, and every
snapshot or E2E evidence change.
