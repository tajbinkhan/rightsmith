#!/bin/bash
# Builds "Rightsmith.app" with its Finder extension inside, signed for this Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
# Homebrew's rustup does not put cargo on the PATH.
command -v cargo >/dev/null || export PATH="$(dirname "$(rustup which cargo)"):$PATH"

# Keep this Mac's user name out of the file paths Rust records in the app.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=~"

./scripts/build-extension.sh &
extension=$!
npx tauri build --bundles app --no-sign
wait "$extension"

APP="build/Rightsmith.app"
TARGET="${CARGO_TARGET_DIR:-src-tauri/target}"
rm -rf "$APP"
ditto "$TARGET/release/bundle/macos/Rightsmith.app" "$APP"
# The linker's debug notes hold file paths from this Mac too.
/usr/bin/strip -S "$APP/Contents/MacOS/rightsmith"
mkdir -p "$APP/Contents/PlugIns"
ditto build/FinderExtension.appex "$APP/Contents/PlugIns/FinderExtension.appex"
# Inside out: the extension carries its own entitlements.
codesign --force --sign - --options runtime --entitlements extension/Extension.entitlements \
  "$APP/Contents/PlugIns/FinderExtension.appex"
codesign --force --sign - --options runtime "$APP"
codesign --verify --deep --strict "$APP"
echo "Built $APP"
