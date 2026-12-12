#!/usr/bin/env bash
# ── Nébula TTY · instalador para antiX (incluido antiX Core) ──────────────
# antiX usa sysvinit y suele traer un usuario sin sudo: el script se apaña
# con sudo si existe y, si no, con su.
#
#   ./install-antix.sh                 instala en /usr/local/bin
#   ./install-antix.sh --user          instala en ~/.local/bin
#   ./install-antix.sh --font grande   fuente de consola más grande
#   ./install-antix.sh --bin ./nebula-tty
#   ./install-antix.sh --uninstall
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib.sh
. "$HERE/scripts/lib.sh"

BIN_SRC=""
DEST="/usr/local/bin"
FONT=""
KEYBOARD=0
UNINSTALL=0

while [ $# -gt 0 ]; do
  case "$1" in
    --bin) BIN_SRC="${2:-}"; shift 2 ;;
    --user) DEST="$REAL_HOME/.local/bin"; shift ;;
    --font) FONT="${2:-}"; shift 2 ;;
    --teclado) [ "${2:-}" = "es" ] || die "sólo sé poner el teclado en «es»"; KEYBOARD=1; shift 2 ;;
    --uninstall) UNINSTALL=1; shift ;;
    -h|--help) common_help "$0"; exit 0 ;;
    *) die "opción desconocida: $1 (prueba --help)" ;;
  esac
done

[ "$UNINSTALL" -eq 1 ] && { uninstall_binary; exit 0; }

ARCH="$(uname -m)"
case "$ARCH" in
  i386|i486|i586|i686|x86) say "antiX de 32 bits ($ARCH): binario i686" ;;
  x86_64|amd64)           say "antiX de 64 bits ($ARCH)" ;;
  *) die "arquitectura no soportada: $ARCH" ;;
esac

if ! grep -qi '^ID=.*antix' /etc/os-release 2>/dev/null; then
  warn "esto no parece antiX; sigo igual (sirve en cualquier Debian)"
fi

# antiX puede no tener sudo; as_root ya prueba su.
if [ "$DEST" = "/usr/local/bin" ]; then
  say "comprobando permisos"
  as_root true
fi

SRC="$(pick_binary "$BIN_SRC")"
install_binary "$SRC" "$DEST"
make_music_dir

# En consola de texto, la fuente es la accesibilidad de verdad.
if [ -n "$FONT" ] || [ "$KEYBOARD" -eq 1 ]; then
  if [ "$FONT" = "normal" ] || [ "$FONT" = "grande" ] || [ -z "$FONT" ]; then
    configure_console "$FONT"
  else
    die "--font acepta «normal» o «grande»"
  fi
  [ "$KEYBOARD" -eq 1 ] && configure_keyboard_es
fi

cat <<EOF

✓ Nébula TTY lista para antiX.

  · ejecuta:            $BIN
  · dentro:             ? ayuda · ctrl+k lanzador · F2 ajustes
  · accesibilidad:      F2 → Accesibilidad (texto grande, contraste, ASCII)
  · fuente de consola:  $0 --font grande   (o --font normal)
  · desinstalar:        $0 --uninstall

En antiX Core no hay X: Nébula se siente en casa desde la primera tecla.
EOF
