#!/usr/bin/env bash
# Genera los paquetes de Linux: .tar.gz portable y .deb instalable.
# Uso: packaging/linux/package.sh <version>
set -euo pipefail

VERSION="${1:?Uso: $0 <version>}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

BIN="target/release/rustdown-edit"
if [ ! -f "$BIN" ]; then
    echo "No se encontró $BIN; ejecuta antes 'cargo build --release'." >&2
    exit 1
fi

DIST="$ROOT/dist"
TARBALL="$DIST/rustdown-edit-${VERSION}-linux-x86_64.tar.gz"
DEB="$DIST/rustdown-edit_${VERSION}_amd64.deb"
STAGE="$DIST/linux-stage"
DEBROOT="$DIST/deb-root"

rm -rf "$STAGE" "$DEBROOT"
mkdir -p "$DIST" "$STAGE"

# Paquete portable .tar.gz
install -m 755 "$BIN" "$STAGE/rustdown-edit"
install -m 644 README.md CHANGELOG.md LICENSE "$STAGE/"
tar -C "$STAGE" -czf "$TARBALL" rustdown-edit README.md CHANGELOG.md LICENSE

# Paquete .deb
mkdir -p \
    "$DEBROOT/DEBIAN" \
    "$DEBROOT/usr/bin" \
    "$DEBROOT/usr/share/applications" \
    "$DEBROOT/usr/share/doc/rustdown-edit"
install -m 755 "$BIN" "$DEBROOT/usr/bin/rustdown-edit"
install -m 644 packaging/linux/rustdown-edit.desktop \
    "$DEBROOT/usr/share/applications/rustdown-edit.desktop"
install -m 644 README.md "$DEBROOT/usr/share/doc/rustdown-edit/README.md"
install -m 644 CHANGELOG.md "$DEBROOT/usr/share/doc/rustdown-edit/CHANGELOG.md"
install -m 644 LICENSE "$DEBROOT/usr/share/doc/rustdown-edit/copyright"

cat > "$DEBROOT/DEBIAN/control" <<EOF
Package: rustdown-edit
Version: ${VERSION}
Section: editors
Priority: optional
Architecture: amd64
Maintainer: ivanimatrix <ivanimatrix@users.noreply.github.com>
Installed-Size: $(du -sk "$DEBROOT/usr" | cut -f1)
Depends: libc6, libxkbcommon0, libx11-6, libgl1, libegl1
Recommends: libwayland-client0
Description: Editor Markdown WYSIWYG para escritorio
 Editor de Markdown WYSIWYG por bloques con formato enriquecido,
 tablas, bloques de código, autoguardado y exportación a PDF, HTML
 y Word (.docx).
EOF

if command -v dpkg-deb >/dev/null 2>&1; then
    dpkg-deb --build --root-owner-group "$DEBROOT" "$DEB"
else
    echo "Aviso: dpkg-deb no está instalado; se omite el paquete .deb." >&2
fi
rm -rf "$STAGE" "$DEBROOT"

echo "Paquetes creados:"
echo "  $TARBALL"
if [ -f "$DEB" ]; then
    echo "  $DEB"
fi
