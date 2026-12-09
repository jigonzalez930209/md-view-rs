#!/usr/bin/env bash
set -euo pipefail
# Run on an Apple Silicon Mac with the release binary built for aarch64-apple-darwin.
VERSION="${VERSION:-1.0.0-rc.17}"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APP="$ROOT/dist/MD View.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/aarch64-apple-darwin/release/mdview" "$APP/Contents/MacOS/mdview"
cp "$ROOT/packaging/macos/Info.plist" "$APP/Contents/Info.plist"
cp "$ROOT/assets/icons/mdview.icns" "$APP/Contents/Resources/mdview.icns"
codesign --force --deep --options runtime --entitlements "$ROOT/packaging/macos/entitlements.plist" --sign "${CODESIGN_IDENTITY:?set CODESIGN_IDENTITY}" "$APP"
hdiutil create -volname "MD View" -srcfolder "$APP" -ov -format UDZO "$ROOT/dist/MD-View-$VERSION.dmg"
if [ -n "${NOTARY_PROFILE:-}" ]; then
  xcrun notarytool submit "$ROOT/dist/MD-View-$VERSION.dmg" --keychain-profile "$NOTARY_PROFILE" --wait
  xcrun stapler staple "$ROOT/dist/MD-View-$VERSION.dmg"
fi
