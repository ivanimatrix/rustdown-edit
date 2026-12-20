#!/bin/sh
# Instalador de rustdown-edit para cualquier distribución Linux.
#
# Instala el programa, el acceso al menú de aplicaciones y los iconos.
# Por defecto instala solo para el usuario actual (no necesita root) en
# ~/.local; con --system instala en /usr/local para todos los usuarios.
#
# Uso:
#   ./install.sh                     Instalar para el usuario actual.
#   sudo ./install.sh --system       Instalar para todos los usuarios.
#   ./install.sh --prefix /opt/app   Instalar en un prefijo concreto.
#   ./install.sh --uninstall         Desinstalar.
#
# Opciones:
#   --system            Instala en /usr/local (requiere root).
#   --prefix DIR        Prefijo de instalación (por defecto ~/.local).
#   --source DIR        Directorio con el binario, iconos y .desktop.
#   --uninstall         Elimina una instalación previa.
#   --no-desktop        No integra en el menú de aplicaciones.
#   -h, --help          Muestra esta ayuda.

set -eu

PROG=rustdown-edit
PREFIX="${HOME:-/root}/.local"
PREFIX_SET=0
SYSTEM=0
UNINSTALL=0
DESKTOP=1
SRC=""

usage() {
    sed -n '2,26p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
    printf 'Error: %s\n' "$*" >&2
    exit 1
}

while [ $# -gt 0 ]; do
    case "$1" in
        --system)
            SYSTEM=1
            [ "$PREFIX_SET" = 1 ] || PREFIX=/usr/local
            shift
            ;;
        --prefix)
            [ $# -ge 2 ] || die "--prefix necesita un directorio"
            PREFIX="$2"
            PREFIX_SET=1
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#*=}"
            PREFIX_SET=1
            shift
            ;;
        --source)
            [ $# -ge 2 ] || die "--source necesita un directorio"
            SRC="$2"
            shift 2
            ;;
        --source=*)
            SRC="${1#*=}"
            shift
            ;;
        --uninstall|--remove)
            UNINSTALL=1
            shift
            ;;
        --no-desktop)
            DESKTOP=0
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "opción desconocida: $1 (usa --help)"
            ;;
    esac
done

# Raíz de los archivos de origen (el propio directorio si no se indica).
if [ -z "$SRC" ]; then
    SRC=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fi

BIN_DIR="$PREFIX/bin"
APP_DIR="$PREFIX/share/applications"
ICON_ROOT="$PREFIX/share/icons/hicolor"
DOC_DIR="$PREFIX/share/doc/$PROG"
DESKTOP_FILE="$APP_DIR/$PROG.desktop"

update_caches() {
    if [ -d "$APP_DIR" ] && command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q "$APP_DIR" >/dev/null 2>&1 || true
    fi
    if [ -f "$ICON_ROOT/index.theme" ] && command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f "$ICON_ROOT" >/dev/null 2>&1 || true
    fi
}

if [ "$UNINSTALL" = 1 ]; then
    rm -f "$BIN_DIR/$PROG" "$DESKTOP_FILE"
    if [ -d "$ICON_ROOT" ]; then
        find "$ICON_ROOT" -type f -path "*/apps/$PROG.png" -delete 2>/dev/null || true
    fi
    rm -rf "$DOC_DIR"
    update_caches
    printf 'rustdown-edit desinstalado de %s\n' "$PREFIX"
    exit 0
fi

if [ "$SYSTEM" = 1 ] && [ "$(id -u)" != 0 ]; then
    die "instalar en /usr/local requiere root; usa: sudo $0 --system"
fi

# Raíz del proyecto (para ejecutar el instalador desde el árbol de código).
ROOT="$SRC"
dir="$SRC"
for _ in 1 2 3; do
    if [ -f "$dir/Cargo.toml" ]; then
        ROOT="$dir"
        break
    fi
    dir="$dir/.."
done

# Localiza el binario: junto al instalador, en target/release o en el PATH.
BIN=""
if [ -x "$SRC/$PROG" ]; then
    BIN="$SRC/$PROG"
elif [ -f "$ROOT/target/release/$PROG" ]; then
    BIN="$ROOT/target/release/$PROG"
elif command -v "$PROG" >/dev/null 2>&1; then
    BIN=$(command -v "$PROG")
fi
[ -n "$BIN" ] || die "no se encontró el binario '$PROG' (usa --source DIR)"

# Iconos y archivo .desktop de origen.
ICONS=""
for d in "$SRC/icons" "$ROOT/assets/icons"; do
    if [ -d "$d" ]; then
        ICONS="$d"
        break
    fi
done

DESKTOP_SRC=""
for f in "$SRC/$PROG.desktop" "$ROOT/packaging/linux/$PROG.desktop"; do
    if [ -f "$f" ]; then
        DESKTOP_SRC="$f"
        break
    fi
done

mkdir -p "$BIN_DIR"
cp "$BIN" "$BIN_DIR/$PROG"
chmod 755 "$BIN_DIR/$PROG"

if [ -n "$ICONS" ]; then
    for icon in "$ICONS"/*.png; do
        [ -f "$icon" ] || continue
        size=$(basename "$icon" .png)
        mkdir -p "$ICON_ROOT/$size/apps"
        cp "$icon" "$ICON_ROOT/$size/apps/$PROG.png"
        chmod 644 "$ICON_ROOT/$size/apps/$PROG.png"
    done
fi

if [ "$DESKTOP" = 1 ] && [ -n "$DESKTOP_SRC" ]; then
    mkdir -p "$APP_DIR"
    # Exec absoluto: funciona aunque ~/.local/bin no esté en el PATH.
    sed -e "s|^Exec=.*|Exec=\"$BIN_DIR/$PROG\" %F|" \
        -e "s|^TryExec=.*|TryExec=$BIN_DIR/$PROG|" \
        "$DESKTOP_SRC" > "$DESKTOP_FILE"
    chmod 644 "$DESKTOP_FILE"
fi

mkdir -p "$DOC_DIR"
for doc in README.md CHANGELOG.md LICENSE; do
    if [ -f "$SRC/$doc" ]; then
        cp "$SRC/$doc" "$DOC_DIR/$doc"
    elif [ -f "$ROOT/$doc" ]; then
        cp "$ROOT/$doc" "$DOC_DIR/$doc"
    fi
done

update_caches

printf 'rustdown-edit instalado en %s\n' "$BIN_DIR/$PROG"
case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *)
        if [ "$SYSTEM" = 0 ]; then
            printf '\nAviso: %s no está en el PATH.\n' "$BIN_DIR"
            printf 'Añádelo con:  export PATH="%s:$PATH"\n' "$BIN_DIR"
        fi
        ;;
esac
if [ "$DESKTOP" = 1 ] && [ -n "$DESKTOP_SRC" ]; then
    printf 'Acceso creado en %s\n' "$DESKTOP_FILE"
fi
