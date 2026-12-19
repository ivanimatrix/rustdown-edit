#!/usr/bin/env bash
# Crea el bundle .app y el instalador .dmg para macOS.
# Uso: packaging/macos/package.sh <version> <macos-arm64|macos-x86_64>
set -euo pipefail

VERSION="${1:?Uso: $0 <version> <macos-arm64|macos-x86_64>}"
PLATFORM="${2:?Uso: $0 <version> <macos-arm64|macos-x86_64>}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

BIN="target/release/rustdown-edit"
if [ ! -f "$BIN" ]; then
    echo "No se encontró $BIN; ejecuta antes 'cargo build --release'." >&2
    exit 1
fi

DIST="$ROOT/dist"
APP="$DIST/rustdown-edit.app"
DMG_DIR="$DIST/dmg-stage"
DMG="$DIST/rustdown-edit-${VERSION}-${PLATFORM}.dmg"

rm -rf "$APP" "$DMG_DIR" "$DMG"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

install -m 755 "$BIN" "$APP/Contents/MacOS/rustdown-edit"
sed "s/__VERSION__/${VERSION}/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
install -m 644 LICENSE "$APP/Contents/Resources/LICENSE"
install -m 644 assets/icon.icns "$APP/Contents/Resources/rustdown-edit.icns"

# Firma ad-hoc para que macOS permita ejecutar el binario en Apple Silicon.
codesign --force --deep --sign - "$APP"

mkdir -p "$DMG_DIR"
cp -R "$APP" "$DMG_DIR/"
ln -s /Applications "$DMG_DIR/Applications"
hdiutil create -volname "rustdown-edit" -srcfolder "$DMG_DIR" -ov -format UDZO "$DMG"

rm -rf "$APP" "$DMG_DIR"

echo "Instalador creado:"
echo "  $DMG"
