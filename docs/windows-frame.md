# Windows: content offset in the undecorated window

MD View's window has no OS decorations (crisol draws the title bar). On some Windows 10
machines with the legacy Intel HD OpenGL driver the content is drawn shifted right and down
and squashed, and the pointer looks offset. Graf hit the same bug; its notes are in
`graf_rs/docs/WINDOWS_FRAME_ROADMAP.md`.

## Causes and fixes (all in `crisol-window`)

1. winit writes `WS_CAPTION | WS_BORDER` back on every flag change, and the driver places
   the GL surface below that caption. Filtered in `WM_STYLECHANGING` (crisol 1.16.6).
2. The driver keeps presenting the last frame stretched over the new geometry until a new
   frame is drawn, and egui only redraws on input. The window procedure now requests a
   repaint on `WM_WINDOWPOSCHANGED`, `WM_SIZE`, `WM_STYLECHANGED` and `WM_DPICHANGED`, and
   keeps repainting for 300 ms (`REPAINT_AFTER_CHANGE`), then goes idle.
3. If a maximized window is still offset on the affected machine (as happened in Graf),
   the fallback is the system title bar on Windows.

## Evidence (2026-12-11)

Intel HD Graphics 9.17.10.4459, Windows 10 19044, 1366 × 768 at 100 %, MD View 1.0.0-rc.17
build from the fix branch, 35 measurements per variant:

| Variant | Restored | Maximized | Pointer |
|---|---|---|---|
| `mdview-frame-debug-sin-parches.bat` (`CRISOL_FRAME_FIX=0`) | drawn +8 px right, +30 px down | +23 px down | same offset as the drawing |
| `mdview-frame-debug-sin-repintado.bat` (style filter only) | 0 px | 0 px | 0 px |
| `mdview-frame-debug.bat` (filter + repaint) | 0 px | 0 px | 0 px |

Unlike Graf, MD View needs neither the system title bar nor, on this machine, the repaint;
the repaint stays as a guard for drivers that keep a stale frame. A few "cross not found"
steps right after a restore from the taskbar are the probe reading the screen before egui
has seen the pointer; the steps that follow measure 0.

## Diagnostics

| Variable | Effect |
|---|---|
| `CRISOL_FRAME_DEBUG=1` | Magenta frame on egui's content edge, green crosshair at egui's pointer, log in `%TEMP%\crisol-frame.log`. Never forces repaints. |
| `CRISOL_FRAME_REPAINT=0` | Style filter on, repaint after change off (rc.12 behaviour). |
| `CRISOL_FRAME_FIX=0` | Every frame correction off (plain winit). |

## Probe

`scripts/windows/mdview-frame-probe.ps1` (run through the three `.bat` files) restores,
maximizes, minimizes and refocuses the window, moves and drags the pointer, and measures
the render and pointer offsets in screenshots; it zips everything next to the script. The
`Windows frame probe` workflow runs it on hosted runners (Mesa llvmpipe, which never shows
the driver bug) and uploads `frame-debug-bundle` (mdview.exe plus the scripts) for the
affected machine. Read `LEEME-frame-debug.txt` in the bundle.

## Rule

A change to the window setup, winit/eframe, or `crisol-window` must be checked on the
affected machine with all three `.bat` files before a release. Both offsets must be 0.
