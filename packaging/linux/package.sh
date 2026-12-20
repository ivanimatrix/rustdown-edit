#!/usr/bin/env bash
# Genera los paquetes instalables de Linux:
#   - .run      instalador autocontenido universal (cualquier distribución)
#   - .deb      Debian, Ubuntu, Mint…
#   - .rpm      Fedora, RHEL, openSUSE… (si rpmbuild está disponible)
#   - .AppImage aplicación portable de un solo archivo (si appimagetool está)
#   - .tar.gz   portable con install.sh para instalar sin root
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
RUN="$DIST/rustdown-edit-${VERSION}-linux-x86_64.run"
DEB="$DIST/rustdown-edit_${VERSION}_amd64.deb"
APPIMAGE="$DIST/rustdown-edit-${VERSION}-linux-x86_64.AppImage"
STAGE="$DIST/linux-stage"
DEBROOT="$DIST/deb-root"
RUNSTAGE="$DIST/run-stage"
APPDIR="$DIST/AppDir"
ICON_SIZES=(16 24 32 48 64 128 256 512)

rm -rf "$STAGE" "$DEBROOT" "$RUNSTAGE" "$APPDIR"
mkdir -p "$DIST" "$STAGE"

# Contenido común de los paquetes portables.
install -m 755 "$BIN" "$STAGE/rustdown-edit"
install -m 755 packaging/linux/install.sh "$STAGE/install.sh"
install -m 644 README.md CHANGELOG.md LICENSE "$STAGE/"
install -m 644 packaging/linux/rustdown-edit.desktop "$STAGE/rustdown-edit.desktop"
mkdir -p "$STAGE/icons"
for size in "${ICON_SIZES[@]}"; do
    install -m 644 "assets/icons/${size}x${size}.png" "$STAGE/icons/${size}x${size}.png"
done

# ── .tar.gz portable ────────────────────────────────────────────────
tar -C "$STAGE" -czf "$TARBALL" \
    rustdown-edit install.sh README.md CHANGELOG.md LICENSE rustdown-edit.desktop icons

# ── .run: instalador autocontenido universal ────────────────────────
# Cabecera + carga comprimida al final. Se ejecuta con `sh archivo.run`
# (o directamente si es ejecutable) en cualquier distribución Linux.
mkdir -p "$RUNSTAGE"
cp -R "$STAGE/." "$RUNSTAGE"
PAYLOAD="$DIST/run-payload.tar.gz"
tar -C "$RUNSTAGE" -czf "$PAYLOAD" .
cat > "$RUN" <<'HEADER'
#!/bin/sh
# Instalador autocontenido de rustdown-edit para cualquier Linux.
# Ejecuta: sh este-archivo.run [opciones de install.sh]
#   --system           instala en /usr/local (requiere root)
#   --prefix DIR       instala en un prefijo concreto
#   --uninstall        desinstala
set -eu
SELF="$0"
LINE=$(awk '/^__PAYLOAD_BELOW__$/{print NR + 1; exit 0}' "$SELF")
TMP=$(mktemp -d "${TMPDIR:-/tmp}/rustdown-edit.XXXXXX")
cleanup() { rm -rf "$TMP"; }
trap cleanup EXIT HUP INT TERM
tail -n +"$LINE" "$SELF" | tar -xz -C "$TMP"
sh "$TMP/install.sh" --source "$TMP" "$@"
exit 0
__PAYLOAD_BELOW__
HEADER
cat "$PAYLOAD" >> "$RUN"
chmod 755 "$RUN"
rm -f "$PAYLOAD"

# ── .deb ────────────────────────────────────────────────────────────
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
for size in "${ICON_SIZES[@]}"; do
    install -Dm644 "assets/icons/${size}x${size}.png" \
        "$DEBROOT/usr/share/icons/hicolor/${size}x${size}/apps/rustdown-edit.png"
done

cat > "$DEBROOT/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
fi
exit 0
EOF
cat > "$DEBROOT/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications >/dev/null 2>&1 || true
fi
exit 0
EOF
chmod 755 "$DEBROOT/DEBIAN/postinst" "$DEBROOT/DEBIAN/postrm"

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

# ── .rpm ────────────────────────────────────────────────────────────
if command -v rpmbuild >/dev/null 2>&1; then
    RPMROOT="$DIST/rpmbuild"
    rm -rf "$RPMROOT"
    mkdir -p "$RPMROOT"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}
    SPEC="$RPMROOT/SPECS/rustdown-edit.spec"
    {
        cat <<EOF
%global debug_package %{nil}
%define _build_id_links none
Name: rustdown-edit
Version: ${VERSION}
Release: 1
Summary: Editor Markdown WYSIWYG para escritorio
License: MIT
URL: https://github.com/ivanimatrix/rustdown-edit
BuildArch: x86_64
AutoReqProv: no

%description
Editor de Markdown WYSIWYG por bloques con formato enriquecido,
tablas, bloques de código, autoguardado y exportación a PDF, HTML
y Word (.docx).

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}/usr/bin
mkdir -p %{buildroot}/usr/share/applications
mkdir -p %{buildroot}/usr/share/doc/rustdown-edit
install -m 755 "$ROOT/$BIN" %{buildroot}/usr/bin/rustdown-edit
install -m 644 "$ROOT/packaging/linux/rustdown-edit.desktop" \
    %{buildroot}/usr/share/applications/rustdown-edit.desktop
install -m 644 "$ROOT/README.md" %{buildroot}/usr/share/doc/rustdown-edit/README.md
install -m 644 "$ROOT/CHANGELOG.md" %{buildroot}/usr/share/doc/rustdown-edit/CHANGELOG.md
install -m 644 "$ROOT/LICENSE" %{buildroot}/usr/share/doc/rustdown-edit/LICENSE
EOF
        for size in "${ICON_SIZES[@]}"; do
            cat <<EOF
mkdir -p %{buildroot}/usr/share/icons/hicolor/${size}x${size}/apps
install -m 644 "$ROOT/assets/icons/${size}x${size}.png" \
    %{buildroot}/usr/share/icons/hicolor/${size}x${size}/apps/rustdown-edit.png
EOF
        done
        cat <<EOF

%files
/usr/bin/rustdown-edit
/usr/share/applications/rustdown-edit.desktop
/usr/share/icons/hicolor/*/apps/rustdown-edit.png
/usr/share/doc/rustdown-edit/README.md
/usr/share/doc/rustdown-edit/CHANGELOG.md
/usr/share/doc/rustdown-edit/LICENSE

%changelog
* $(LC_ALL=C date +"%a %b %d %Y") ivanimatrix <ivanimatrix@users.noreply.github.com> - ${VERSION}-1
- Versión ${VERSION}
EOF
    } > "$SPEC"
    if rpmbuild --define "_topdir $RPMROOT" -bb "$SPEC" >/dev/null 2>&1; then
        cp "$RPMROOT"/RPMS/x86_64/*.rpm "$DIST/"
    else
        echo "Aviso: rpmbuild falló; se omite el paquete .rpm." >&2
    fi
    rm -rf "$RPMROOT"
else
    echo "Aviso: rpmbuild no está instalado; se omite el paquete .rpm." >&2
fi

# ── .AppImage ───────────────────────────────────────────────────────
if command -v appimagetool >/dev/null 2>&1; then
    mkdir -p \
        "$APPDIR/usr/bin" \
        "$APPDIR/usr/share/applications" \
        "$APPDIR/usr/share/icons/hicolor/256x256/apps"
    install -m 755 "$BIN" "$APPDIR/usr/bin/rustdown-edit"
    install -m 644 packaging/linux/rustdown-edit.desktop \
        "$APPDIR/usr/share/applications/rustdown-edit.desktop"
    install -m 644 assets/icons/256x256.png \
        "$APPDIR/usr/share/icons/hicolor/256x256/apps/rustdown-edit.png"
    # appimagetool requiere el .desktop y el icono en la raíz del AppDir.
    cp packaging/linux/rustdown-edit.desktop "$APPDIR/rustdown-edit.desktop"
    cp assets/icons/256x256.png "$APPDIR/rustdown-edit.png"
    ln -sf rustdown-edit.png "$APPDIR/.DirIcon"
    cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
exec "$HERE/usr/bin/rustdown-edit" "$@"
EOF
    chmod 755 "$APPDIR/AppRun"
    if ARCH=x86_64 appimagetool --no-appstream "$APPDIR" "$APPIMAGE" >/dev/null 2>&1; then
        :
    else
        echo "Aviso: appimagetool falló; se omite el .AppImage." >&2
        rm -f "$APPIMAGE"
    fi
else
    echo "Aviso: appimagetool no está instalado; se omite el .AppImage." >&2
fi

rm -rf "$STAGE" "$DEBROOT" "$RUNSTAGE" "$APPDIR"

echo "Paquetes creados:"
for f in "$RUN" "$TARBALL" "$DEB" "$DIST"/rustdown-edit-"${VERSION}"-1.x86_64.rpm "$APPIMAGE"; do
    if [ -f "$f" ]; then
        echo "  $f"
    fi
done
