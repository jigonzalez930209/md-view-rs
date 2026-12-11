#!/usr/bin/env bash
# Automated macOS platform checks for MD View (see docs/release-checks.md).
# Run by .github/workflows/platform-checks.yml on a hosted Apple Silicon runner.
#
# Usage: macos.sh DMG FIXTURES OUT VERSION
# Hard checks fail the job; soft checks (keystrokes through System Events, which need an
# Accessibility grant the runner may not have) only warn.
set -uo pipefail

DMG=$1 FIXTURES=$2 OUT=$3 VERSION=$4
mkdir -p "$OUT/shots" "$OUT/logs"
SUMMARY="$OUT/summary.md"
printf '| Check | Result | Detail |\n|---|---|---|\n' >"$SUMMARY"
FAILED=0
APP_DIR="/Applications/MD View.app"
EXE="$APP_DIR/Contents/MacOS/mdview"
APP_PID=""

record() { # name ok(0/1) detail [soft]
  local status
  if [[ $2 == 0 ]]; then status=PASS; elif [[ ${4:-} == soft ]]; then status=WARN; else status=FAIL; FAILED=1; fi
  echo "[$status] $1 $3"
  printf '| %s | %s | %s |\n' "$1" "$status" "${3//|//}" >>"$SUMMARY"
}
check() { "$@" >/dev/null 2>&1 && echo 0 || echo 1; }
shot() { screencapture -x "$OUT/shots/$1.png" 2>/dev/null || true; }
logtext() { cat "$OUT/logs/$1"/* 2>/dev/null; }
wait_log() { # tag pattern seconds
  local deadline=$((SECONDS + ${3:-30}))
  while ((SECONDS < deadline)); do
    logtext "$1" | grep -Eq "$2" && return 0
    sleep 0.3
  done
  return 1
}
launch() { # tag [args...]
  local tag=$1; shift
  mkdir -p "$OUT/logs/$tag"
  MDVIEW_LOG_DIR="$OUT/logs/$tag" "$EXE" "$@" >"$OUT/logs/$tag.stdout" 2>&1 &
  APP_PID=$!
}
stop() {
  [[ -n $APP_PID ]] && kill "$APP_PID" 2>/dev/null
  # A second instance would forward its paths to a leftover primary instead of starting.
  pkill -f "$EXE" 2>/dev/null
  APP_PID=""
  sleep 1
}
keys() { # AppleScript statements for System Events
  osascript -e 'tell application "System Events" to tell (first process whose unix id is '"$APP_PID"')' \
    -e 'set frontmost to true' -e "$1" -e 'end tell' >/dev/null 2>&1
}

ACCENTED="$FIXTURES/Carpeta con espacios/Ñandú ácido.md"
SOURCE="$FIXTURES/Carpeta con espacios/código fuente.rs"
LARGE="$FIXTURES/large.md"
MIXED="$FIXTURES/mixed-eol.md"

# --- Install from the DMG ---------------------------------------------------------------------
MOUNT=$(mktemp -d)
record 'DMG mounts' "$(check hdiutil attach -nobrowse -readonly -mountpoint "$MOUNT" "$DMG")" ''
rm -rf "$APP_DIR"
cp -R "$MOUNT/MD View.app" /Applications/ 2>/dev/null
hdiutil detach "$MOUNT" >/dev/null 2>&1
record 'app copies to /Applications' "$(check test -x "$EXE")" ''
[[ -x $EXE ]] || { cat "$SUMMARY"; exit 1; }
record 'ad-hoc signature verifies' "$(check codesign --verify --deep --strict "$APP_DIR")" ''
record 'binary is Apple Silicon' "$(check sh -c "lipo -archs '$EXE' | grep -qx arm64")" "$(lipo -archs "$EXE")"
printed=$("$EXE" --version 2>&1)
record '--version prints the release version' "$(check grep -qF "$VERSION" <<<"$printed")" "$printed"

# --- File association -------------------------------------------------------------------------
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
"$LSREGISTER" -f "$APP_DIR"
if brew install duti >/dev/null 2>&1; then
  duti -s org.mdview.MDView .md all 2>/dev/null
  handler=$(duti -x md 2>/dev/null | tr '\n' ' ')
  record '.md can be bound to MD View' "$(check grep -q 'MD View' <<<"$handler")" "$handler"
else
  record '.md can be bound to MD View' 1 'duti unavailable' soft
fi
# Finder hands the file over in an Apple Event, not in argv, and the app reads no environment
# from Finder: look for the open in the default log directory.
DEFAULT_LOGS="$HOME/Library/Application Support/mdview/logs"
mkdir -p "$OUT/logs/association"
rm -f "$DEFAULT_LOGS"/*.log 2>/dev/null
open "$ACCENTED"
deadline=$((SECONDS + 30)); opened=1
while ((SECONDS < deadline)); do
  cp "$DEFAULT_LOGS"/*.log "$OUT/logs/association/" 2>/dev/null
  if logtext association | grep -Eq 'file open path=.*Ñandú ácido\.md'; then opened=0; break; fi
  sleep 0.5
done
record 'opening a .md through Finder opens the file' $opened ''
sleep 2; shot 02-association
osascript -e 'quit app "MD View"' >/dev/null 2>&1
stop

# --- Paths with spaces and accents ------------------------------------------------------------
launch accented "$ACCENTED"
wait_log accented 'file open path=.*Ñandú ácido\.md'
record 'opens a Markdown file with spaces and accents' $? ''
sleep 2; shot 01-accented-markdown
stop

# --- Keyboard shortcuts (soft) ----------------------------------------------------------------
launch shortcuts "$SOURCE"
wait_log shortcuts 'file open path=.*código fuente\.rs'
record 'opens a Rust file with spaces and accents' $? ''
sleep 2
if keys 'key code 119 using command down'; then # Cmd+End
  keys 'keystroke return' && keys 'keystroke "// edited by platform check"' && keys 'keystroke "s" using command down'
  wait_log shortcuts 'file save path=.*código fuente\.rs' 10 && grep -q 'edited by platform check' "$SOURCE"
  record 'Cmd+S saves the edit to disk' $? '' soft
  keys 'keystroke "f" using command down'; sleep 1; shot 03-cmd-f; keys 'key code 53'
  keys 'keystroke "n" using command down'; sleep 1; shot 04-cmd-n
fi
stop

# Unsaved changes: a fresh window, so no find bar or new tab holds the keyboard.
launch quit "$SOURCE"
if wait_log quit 'file open path=.*código fuente\.rs' && sleep 2 && keys 'key code 119 using command down'; then
  keys 'keystroke return'; keys 'keystroke "// unsaved"'; keys 'keystroke "q" using command down'
  wait_log quit 'close requested dirty=true' 10 && kill -0 "$APP_PID" 2>/dev/null
  record 'Cmd+Q with unsaved changes asks first' $? '' soft
  sleep 1; shot 05-cmd-q-unsaved-prompt
else
  record 'System Events can send keystrokes' 1 'no Accessibility grant on this runner' soft
fi
stop

# Quit from outside the app (Apple Event, as the Dock does) with nothing unsaved.
launch quit-clean "$SOURCE"
wait_log quit-clean 'file open path=.*código fuente\.rs' && sleep 2 && osascript -e 'tell application "MD View" to quit' >/dev/null 2>&1
wait_log quit-clean 'macOS asked the app to quit' 15 && sleep 3 && ! kill -0 "$APP_PID" 2>/dev/null
record 'Quit with nothing unsaved ends the app' $? ''
stop

# --- Large file -------------------------------------------------------------------------------
launch large "$LARGE"
wait_log large 'large file loaded path=.*large\.md bytes=[0-9]+ lines=22000[01]' 180
record 'loads the 10.5 MB / 220k-line file' $? "$(logtext large | grep -m1 'large file loaded' | sed 's/.*large file loaded//')"
sleep 2; shot 06-large-file
if keys 'key code 119 using command down'; then
  keys 'keystroke return' && keys 'keystroke "tail edit"' && keys 'keystroke "s" using command down'
  wait_log large 'file save path=.*large\.md' 60 && tail -n 2 "$LARGE" | grep -q 'tail edit'
  record 'saves the edited large file readably' $? '' soft
fi
stop

# --- Mixed line endings survive an open and save without edits --------------------------------
before=$(shasum -a 256 "$MIXED")
launch mixed "$MIXED"
wait_log mixed 'file open path=.*mixed-eol\.md' && keys 'keystroke "s" using command down'
sleep 2; stop
record 'mixed CRLF/LF/CR file is unchanged' "$(check test "$before" = "$(shasum -a 256 "$MIXED")")" ''

# --- Update check and download from a local manifest ------------------------------------------
python3 -m http.server 8765 --bind 127.0.0.1 --directory "$FIXTURES/update" >"$OUT/http.log" 2>&1 &
SERVER_PID=$!
sleep 2
MDVIEW_UPDATE_MANIFEST=http://127.0.0.1:8765/latest.json launch update
wait_log update 'automatic update: downloading 99\.0\.0 MD-View-99\.0\.0-macOS-arm64\.dmg' 60
found=$?
record 'finds the update and picks the arm64 DMG' $found ''
sleep 5
! logtext update | grep -Eq 'automatic update (check|download) failed' && [[ $found == 0 ]]
record 'downloads and verifies the update' $? ''
shot 07-update-dialog
stop
kill "$SERVER_PID" 2>/dev/null

# --- Uninstall --------------------------------------------------------------------------------
rm -rf "$APP_DIR"
"$LSREGISTER" -u "$APP_DIR" >/dev/null 2>&1
record 'removing the app bundle uninstalls it' "$(check test ! -e "$APP_DIR")" ''

[[ -n ${GITHUB_STEP_SUMMARY:-} ]] && { printf '## macOS\n\n'; cat "$SUMMARY"; echo; } >>"$GITHUB_STEP_SUMMARY"
exit $FAILED
