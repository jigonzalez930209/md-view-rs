# Platform and accessibility checks (1.0.x)

H2 (`0.2.0`) is complete and verified locally on Linux. The macOS, Windows, and manual
screen-reader checks in this file are follow-up validation for 1.0.x; they do not block the
1.0.0 tag because the project has no test hardware for them. Report platform issues on GitHub.

Hosted CI runs the common gate (`cargo xtask ci`) on Linux, and an updater build check on
Windows. The Xvfb E2E suite runs locally (`cargo xtask e2e`). The manual
`.github/workflows/platform-checks.yml` workflow (below) runs the test suite and the installer
and app checks on hosted macOS and Windows VMs. The tag-driven
`.github/workflows/release.yml` publishes the Linux, macOS, and Windows assets, and
`.github/workflows/docs.yml` deploys the VitePress documentation. Desktop builds are unsigned by
policy.

## Automated platform checks (GitHub VMs)

The manual workflow `.github/workflows/platform-checks.yml` (Actions → Platform checks → Run
workflow) covers most of the macOS and Windows items below on hosted runners:
`windows-latest` and Apple Silicon `macos-latest`. It runs `cargo test --workspace` (including
the editor snapshots), builds the MSI and the DMG the same way `release.yml` does, and then runs
`scripts/platform/windows.ps1` or `scripts/platform/macos.sh` against fixtures from
`scripts/platform/fixtures.py`:

- on Windows, starting before any software OpenGL is installed (the Direct3D fallback);
- install (per-user MSI, or a DMG copied to `/Applications`), the `.md` association, and `--version`;
- opening `.md` and `.rs` files whose paths have spaces and accents, directly and through the
  shell or Finder;
- Ctrl/Cmd+S, F, N and Q, including the unsaved-changes prompt (soft: synthetic keystrokes can
  be blocked on a runner);
- the 10.5 MB / 220k-line fixture: loading in the background, then editing and saving;
- a mixed CRLF/LF/CR file that stays byte-identical;
- the update check and verified download from a local `latest.json`, which picks the
  MSI or the arm64 DMG;
- uninstall.

Snapshot tolerances live in `kittest.toml`: Linux renders the reference images exactly,
while Windows and macOS may differ by up to 100 anti-aliasing pixels. The rich-media snapshot
has its own Windows references (`media-*-windows.png`), because Windows words the missing-file
error differently and draws Mermaid labels with another font.

The job summary lists PASS, WARN and FAIL for each check. The `platform-<os>` artifact holds
the screenshots, per-check logs and MSI logs. A FAIL fails the job.

What still needs real hardware: IME composition, VoiceOver/NVDA, trackpad gestures, real
Retina and 150 %/200 % scaling, AltGr on a Spanish keyboard, and cancelling a large load by hand.

## Visual snapshots

The editor has four deterministic snapshots:

- light, no wrap
- light, wrap
- dark, no wrap
- dark, wrap

Run them locally:

```sh
cargo test -p mdview-editor --test editor_snapshots
```

The images live in `crates/mdview-editor/tests/snapshots/`. To regenerate after a deliberate
visual change:

```sh
UPDATE_SNAPSHOTS=1 cargo test -p mdview-editor --test editor_snapshots
```

Review every changed PNG before committing it. Do not raise `max_failed_pixels` to hide a
one-pixel layout regression.

The harness uses egui's bundled default fonts and does not install system fonts, so the images
are reproducible on a machine with the same renderer. If a platform renderer produces a small
anti-aliasing difference, record it in the snapshot options rather than changing the editor.

## macOS

Run on Apple Silicon (Intel Macs are not supported):

- [x] Open a Rust file and a Markdown file with spaces and accents in the path. *(platform-checks VM)*
- [ ] Cmd+O, Cmd+S, Cmd+Shift+S, Cmd+N, Cmd+Q and Cmd+F behave correctly.
- [ ] The unsaved-changes prompt appears for Cmd+Q and the window close button.
- [ ] IME: commit Japanese and Simplified Chinese text; verify the cursor advances by characters,
      not bytes, and Backspace removes the committed character.
- [ ] IME: use `DeleteSurrounding` during composition and verify the intended range is deleted.
- [ ] Trackpad scroll, horizontal scroll, and two-finger selection behave correctly.
- [ ] Retina/2x scaling: gutter, text, selection, cursor, and wrapped rows align.
- [ ] Open the 10.5 MB / 220k-line fixture; the loading dialog shows progress, can be cancelled,
      and the editor enters large-file mode after completion.
- [x] Save after editing the large fixture and confirm the file is readable by another editor. *(platform-checks VM)*
- [ ] VoiceOver: focus the editor and verify it reports a text-input role, its value, and selection
      changes; document any limitation.

## Windows

Run on Windows 10 and Windows 11 x64:

- [x] Open a Rust file and a Markdown file with spaces and accents in the path. *(platform-checks VM)*
- [ ] Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+N, Ctrl+Q and Ctrl+F behave correctly.
- [ ] AltGr combinations used by a Spanish keyboard do not trigger editor shortcuts.
- [ ] The unsaved-changes prompt appears for Ctrl+Q and the window close button.
- [ ] IME: commit Japanese and Simplified Chinese text; verify cursor movement and Backspace.
- [ ] IME: use `DeleteSurrounding` during composition and verify the intended range is deleted.
- [ ] 100%, 150%, and 200% display scaling: gutter, text, selection, and wrapped rows align.
- [ ] Open the 10.5 MB / 220k-line fixture; loading progress and cancellation work.
- [x] Save after editing the large fixture and confirm the file is readable by another editor. *(platform-checks VM)*
- [ ] NVDA: focus the editor and verify text-input role, value, and selection announcements;
      document any limitation.

## Linux regression checks

Linux has already been exercised, but repeat these after any dependency upgrade:

- [ ] X11 and Wayland sessions.
- [ ] IME: Japanese and Simplified Chinese commit and surrounding deletion.
- [ ] Orca: editor role, value, and selection announcements.
- [ ] Open the 10.5 MB / 220k-line fixture; load, cancel, edit, and save.
- [ ] Mixed CRLF/LF/CR file round-trips unchanged when saved without edits.

## 1.0.0 release validation

The automated gate must be green before tagging. The manual items below remain follow-up
validation for 1.0.x:

- [ ] The four snapshot tests pass locally.
- [ ] Every macOS and Windows item above is checked on real hardware.
- [ ] The screen-reader item is checked on at least one platform, with limitations documented.
- [ ] The local format, Clippy, test, release-build, and file-length commands pass.
- [ ] No data-loss or input-corruption issue remains open.

## Packaging and updates (`1.0.0`)

Run these local checks before tagging a release:

- [ ] `cargo xtask icons` regenerates all PNG sizes, ICO, and ICNS without errors.
- [ ] `cargo xtask package` produces the tarball, `.deb`, `.rpm`, AppDir, AppImage when the tool is
      available, `SHA256SUMS`, `sbom.cdx.json`, and `latest.json`.
- [ ] `cargo xtask release-check` reports every manifest asset and input.
- [ ] `dpkg-deb -x dist/mdview_1.0.0_amd64.deb /tmp/mdview-deb` then
      `/tmp/mdview-deb/usr/bin/mdview --version` prints `1.0.0`.
- [ ] `rpm -qlp dist/mdview-1.0.0-1.x86_64.rpm` lists the binary, desktop, MIME, metainfo, and
      hicolor icons.
- [ ] `dist/MD-View-1.0.0-x86_64.AppImage --appimage-extract-and-run --version` prints `1.0.0`.
      If the system temporary filesystem is quota-limited, prefix the command with
      `TMPDIR=$PWD/target/tmp`; otherwise the runtime can extract an empty payload and exit 127.
- [ ] A local HTTP server can serve `latest.json` and an asset; the update dialog finds the
      version, downloads it, and verifies SHA-256.
- [ ] A stable build ignores a `latest.json` whose version carries a pre-release suffix.
- [ ] From a writable copy of the AppImage, install the downloaded AppImage; the original file is
      replaced atomically, mode 0755 is kept, and **Restart now** launches the new version.
- [ ] Install a downloaded deb/rpm through the dialog; `pkexec` prompts, the package is upgraded,
      and **Restart now** relaunches the binary.
- [ ] Flatpak: `flatpak update -y` is routed and restart works.
- [ ] With a dirty tab, **Install update** is blocked with a save/discard message.
- [ ] `desktop-file-validate packaging/linux/org.mdview.MDView.desktop` passes on a machine with the tool.
- [ ] `appstreamcli validate packaging/linux/org.mdview.MDView.appdata.xml` passes.
- [ ] On Windows, `build-msi.ps1` produces a per-user MSI and `.md` double-click opens the app.
- [ ] On macOS, `build-dmg.sh` produces an ad-hoc signed Apple Silicon app and `.md` opens it;
      confirm the Gatekeeper warning is documented in the install guide.
- [ ] On Linux, install the deb/rpm/AppImage, double-click a `.md`, uninstall, and confirm the
      association and icons are removed.
- [ ] The unsigned-build policy is documented in the install guide; if signing credentials ever
      become available, the release operator supplies them and never commits them.
