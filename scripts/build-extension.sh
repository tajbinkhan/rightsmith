#!/bin/bash
# Compiles the Finder extension into build/. Needs only Apple's Command Line Tools.
set -euo pipefail
cd "$(dirname "$0")/.."
EXT="build/FinderExtension.appex"
rm -rf "$EXT"
mkdir -p "$EXT/Contents/MacOS"
cp extension/Info.plist "$EXT/Contents/Info.plist"
swiftc -O -target "$(uname -m)-apple-macos13.0" -parse-as-library -application-extension \
  -module-name FinderExtension -framework FinderSync -Xlinker -e -Xlinker _NSExtensionMain \
  extension/*.swift -o "$EXT/Contents/MacOS/FinderExtension"
echo "Built $EXT"
