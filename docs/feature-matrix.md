# Pre-1.0 feature matrix

This page is the acceptance map for the feature set that must stay working before `1.0.0`.
The fixture workspace at `examples/v1-workspace` contains five folders nested one inside the
next, with Markdown and source/data files alternating at every level. Open it from the
repository root:

```sh
cargo run -p mdview-app -- examples/v1-workspace \
  examples/v1-workspace/level1/level2/level3/level4/level5/showcase.md
```

## Fixture layout

```text
examples/v1-workspace/
├── README.md
├── config.json
├── media/                 (viewer fixtures; see media/README.md)
│   ├── images/            one still image per supported format
│   ├── animated/          GIF, WebP, APNG, and animated SVG samples
│   ├── documents/         guide.pdf, six pages of mixed sizes
│   ├── video/             MP4, WebM, MKV, a rotated MOV, and formats/ (one per codec)
│   └── tables/            CSV, TSV, PSV, semicolon CSV, and a 5,000-row CSV
└── level1/
    ├── notes.md
    ├── build.sh
    └── level2/
        ├── guide.md
        ├── data.csv
        └── level3/
            ├── reference.md
            ├── sample.py
            └── level4/
                ├── component.tsx
                ├── notes.txt
                └── level5/
                    ├── showcase.md
                    ├── deep.rs
                    ├── image.png
                    ├── mark.svg
                    └── diagram.mmd
```

`showcase.md` is the render matrix. It includes fenced Rust, JSON, and Bash blocks,
a weighted full-width table, task and ordered lists, inline and display LaTeX, a local PNG,
a local SVG, two Mermaid diagrams (flowchart and sequence), an alert, a quote, a footnote,
and a horizontal rule.

## Feature acceptance

| Feature | Implementation | Automated evidence |
|---|---|---|
| Five-level lazy workspace tree | `mdview-workspace` loads children on expansion | `v1_feature_workspace_has_five_nested_levels`; E2E `deep/nested/three/four/five` |
| Expansion survives watcher refreshes | `refresh_dir` records expanded descendants and re-applies them after rescanning | `refreshing_a_parent_keeps_nested_expansion`; E2E waits 1.4 s after `touch` and opens `final.md` |
| Markdown/GFM | `mdview-markdown` with tables, tasks, footnotes, strikethrough, alerts, heading attributes, math | parser tests and `preview-light`/`preview-dark` snapshots |
| Syntax-highlighted code | `mdview-syntax` (syntect/two-face), language header, copy, 19 px line height, horizontal scrolling | `media-*` and `preview-*` snapshots; E2E code block stage |
| LaTeX | `mdview-media` RaTeX layout; inline and display formulas use the Reading equation size | `common_formulas_render`, `one_hundred_formulas_render`; `media-light`/`media-dark` snapshots |
| Raster images | `mdview-media` local and cached remote images with lightbox | `media-*` snapshots; E2E local and HTTP PNG assets |
| SVG | `crisol::svg`/`resvg` rasterization, static and supported SMIL/CSS animation | `media-*` snapshots; E2E local and HTTP animated SVG assets |
| Mermaid | `merman` (Mermaid's layout and themes in Rust), no browser or JS engine | `mermaid_tests.rs` diagram corpus and overlap regressions; flowchart and sequence in `media-*` and E2E |
| Image documents | PNG, JPEG, GIF, WebP, BMP, TIFF, and SVG open in the fitted viewer with zoom, pan, fit, actual size, lightbox, and SVG animation | `image_documents_open_in_the_viewer_and_never_edit`; E2E image zoom/pan/lightbox stage |
| Reading layout | Reading tab: 5–40% margin slider with independent body, heading, code, table, and equation sizes | `preview-*` snapshots; E2E drags the margin slider and edits body and equation sizes |
| Viewer plugins | Compile-time `ViewerPlugin`/`ViewerInstance` registry for read-only formats; image viewer built in | `image_paths_select_the_image_plugin`; E2E opens SVG/PNG documents |
| Tab close affordance | Close button stays visible while the pointer is anywhere on the tab | tab-bar snapshot and hover interaction |
| List alignment | Bullets, numbers, and task boxes are vertically centered on the first text line | `preview-*` snapshots |
| Workbench layout | Explorer under the menu, no activity rail, tabs in the editor column, title-bar history/search/document name | E2E initial/search/back screenshots; `sidebar`/`tab-bar`/`header` 1×/2× snapshots |
| Explorer selection | The active tab expands, scrolls to, and marks its file; open files outside the workspace appear in a fixed **External files** group where only rename is available | `sidebar-external` snapshot; `active_workspace_file_expands_its_ancestors`; manual external-tab check |
| View modes | View/Editor/Split icon segmented control; unsupported modes disabled for images and code | E2E segmented-mode stage; `tab-bar` snapshots |
| Search | document and workspace scopes, grouped results, cancellable worker, preview highlighting | `search::tests`; E2E workspace search, activation, and back history |
| Find overlay | floating find/replace with icon toggles, counts, and no viewport shift | E2E find overlay screenshot; editor tests |
| Editor style | font size, line height, scroll beyond last line, indent guides, whitespace, matching gutter | `style::tests`; E2E editor settings and scroll-end tests |
| Editor focus | Entering Editor/Split, activating a tab, and closing find/goto focus the editor; arrows, typing, and copy/paste work without a click | E2E types after Edit mode without clicking; editor focus tests |
| LaTeX insertion | Edit menu, command palette, and `Ctrl/Cmd+Shift+M` insert a display-math block on its own lines | `latex_block_is_inserted_on_its_own_lines`; `latex_block_pushes_existing_text_to_a_new_line` |
| Markdown formatting bar | Heading menu, bold, italic, underline (`<ins>`), quote, code, link, Word-style table grid, bulleted/numbered/task lists; toggles with pressed state; `Ctrl/Cmd+B/I/U/K`; palette **Format:** commands | `markdown_tests`; `format_bar::tests`; E2E markdown stage |
| Formula editor | Formatting-bar equation gallery (Σ) and editor (√x, `Alt+=`, Edit menu, palette); template palette at one type size with Tab-cycled `\square` placeholders; live preview; source-to-formula hover that never changes the layout; double-click editing from the editor and preview, context menu for math fences | `math_source::tests`; `mdview_markdown` `math` tests; `md_math_tests`; `math_editor::tests`; `equation_buttons_open_the_gallery_and_the_editor`; `every_equation_label_is_translated`; manual Xvfb run |
| Markdown lists and tables | Enter continues items and renumbers, Enter on an empty item outdents or ends the list, Tab/Shift+Tab nest; Tab walks table cells, aligns columns, and adds rows | `markdown_tests`; `md_syntax`/`md_table` unit tests; E2E markdown stage |
| Scroll ends | stable editor offset and sticky preview bottom with media/tables | `scroll_end.rs` tests; E2E split-end diagnostics |
| Tables | weighted columns fill the reading width, header surface, zebra rows, separators, and clickable links inside cells | `preview-*` snapshots; E2E opens `docs/guide.md` from a table link |
| Editor and preview sync | Rope editor, split view, block-anchor bidirectional scroll, end-aware mapping | workspace tests, split snapshots, E2E scroll stress and `scroll_end.rs` |
| Split zoom and end stability | Continuous invertible offset map, sticky leader, clamped and discarded out-of-range passes, exact end and zoom re-lock | `split_sync` unit and frame tests (rendered-pixel zoom test), `scroll_end.rs`, E2E split-zoom stage with zero `split overshoot` |
| 120 Hz scrolling | block-virtualized preview, release frame-budget gate | `cargo xtask perf`; release E2E `over_8.33ms=0` |
| Diagnostics | two rotating 512 KiB logs, 1 MiB hard cap | E2E log-size assertion and `docs/logging.md` |

## Commands

```sh
cargo test -p mdview-workspace --lib
cargo test -p mdview-media
cargo test -p mdview-render
cargo test --workspace
MDVIEW_E2E_PROFILE=release cargo xtask e2e
cargo xtask perf
cargo xtask release-check
```

The release E2E screenshots land in `target/e2e/` (gitignored). The nested-folder proof is
`08a-nested-folders.png`; it is taken after the five folders are expanded and a root file is
touched, so the watcher has refreshed the tree.

## Deferred after 1.0

PDF viewing, printing, the public external plugin contract, AI features, and signed Windows/macOS
artifacts remain outside the pre-1.0 feature gate. Hosted CI and the internal viewer-plugin
registry are now part of the gate.
