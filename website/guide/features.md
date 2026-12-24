# Feature matrix

The 1.0.0-rc.20 release covers the following surface. The repository's
`docs/feature-matrix.md` records the test or snapshot evidence for each row.

## Application

| Feature | Status |
|---|---|
| Native desktop shell, no webview | Yes |
| Windows, macOS, Linux builds | Yes (unsigned by policy) |
| Tabs, recent files, session restore | Yes |
| Lazy workspace tree and watcher | Yes |
| Active tab reveal and external-files group | Yes |
| Document outline | Yes |
| Command palette, Quick Open, keyboard menus | Yes |
| English, Spanish, pseudo-locale | Yes |
| Nine themes, light/dark and system follow | Yes |
| 0.8–2.0 UI zoom, 2× snapshots | Yes |
| Atomic save, conflict diff, missing-file recovery | Yes |

## Markdown

| Feature | Status |
|---|---|
| CommonMark and GFM | Yes |
| GitHub-parity preview layout | Yes |
| Tables, tasks, alerts, footnotes | Yes |
| Safe HTML subset | Yes |
| Syntax-colored code fences | Yes |
| LaTeX inline and display math | Yes |
| Mermaid flowcharts and sequence diagrams | Yes |
| Local PNG/JPEG/GIF/WebP/BMP/TIFF/SVG | Yes |
| ICO, TGA, HDR, EXR, PNM, QOI, Farbfeld, JPEG XL | Yes |
| Animated GIF, WebP, and APNG | Yes |
| PDF viewer (continuous pages, zoom, page navigation) | Yes |
| Video viewer with audio (MP4, MKV, WebM, AVI, MPEG-TS/PS, FLV; pure Rust; downscaled to max 1920 px wide) | Yes |
| Cached remote images | Yes |
| Animated SVG (SMIL motion, splines, CSS keyframes with easing) | Yes |
| Image zoom, pan, fit, lightbox | Yes |

## Editor

| Feature | Status |
|---|---|
| Virtualized rows | Yes |
| Syntax highlighting with per-line cache | Yes |
| Find/replace with regex | Yes |
| Go to line | Yes |
| Wrap (per kind of document) and line numbers | Yes |
| Encoding and EOL detection | Yes |
| Mixed-EOL preservation | Yes |
| Large-file mode with background load | Yes |
| IME commit and surrounding delete coverage | Yes |
| Scroll-beyond-last-line and split sync | Yes |
| Equation gallery and formula editor (live preview, source-to-formula hover) | Yes |
| CSV/TSV spreadsheet grid with in-place editing | Yes |

## Packaging

| Platform | Assets |
|---|---|
| Linux | tarball, deb, RPM, AppImage, Flatpak |
| macOS | `.app` in a DMG and zip; unsigned by policy |
| Windows | per-user MSI and portable zip; unsigned by policy |
| Release metadata | SHA-256 checksums, CycloneDX SBOM, update manifest |
| Update verification | SHA-256 before install; AppImage/deb/RPM/MSI/DMG routing |

## Known 1.0.0-rc.20 limitations

- Videos wider than 1920 px (such as 4K) are downscaled to at most 1920 px wide (preserving aspect
  ratio) during RGBA conversion so pure-Rust software playback stays smooth.

- macOS and Windows builds are unsigned by policy: the project has no Apple Developer ID or
  Windows Authenticode certificate. Releases publish checksums and an SBOM; the install guide
  documents the Gatekeeper and SmartScreen warnings.
- The Windows MSI is per-user and registers Markdown associations under `HKCU`; no machine-wide
  installer is published.
- Arabic and Hebrew text is not reordered right to left, and input methods do not receive the
  surrounding text (egui and winit now come from crates.io instead of patched forks).
- The manual screen-reader and real-hardware checks in `docs/release-checks.md` are documented as
  follow-up validation; report any platform issue on GitHub.
