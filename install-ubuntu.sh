#!/usr/bin/env bash
# ── Nébula TTY · instalador para Ubuntu / Debian y derivados ──────────────
# Pensado para Ubuntu Server y cualquier Debian sin escritorio.
#
#   ./install-ubuntu.sh               instala en /usr/local/bin
#   ./install-ubuntu.sh --user       instala en ~/.local/bin
#   ./install-ubuntu.sh --font grande
#   ./install-ubuntu.sh --uninstall
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=scripts/lib.sh
. "$HERE/scripts/lib.sh"

BIN_SRC=""
DEST="/usr/local/bin"
FONT=""
UNINSTALL=0

while [ $# -gt 0 ]; do
  case "$1" in
    --bin) BIN_SRC="${2:-}"; shift 2 ;;
    --user) DEST="$REAL_HOME/.local/bin"; shift ;;
    --font) FONT="${2:-}"; shift 2 ;;
    --uninstall) UNINSTALL=1; shift ;;
    -h|--help) common_help "$0"; exit 0 ;;
    *) die "opción desconocida: $1 (prueba --help)" ;;
  esac
done

[ "$UNINSTALL" -eq 1 ] && { uninstall_binary; exit 0; }

say "Ubuntu/Debian detectado ($(uname -m))"
[ "$DEST" = "/usr/local/bin" ] && as_root true

SRC="$(pick_binary "$BIN_SRC")"
install_binary "$SRC" "$DEST"
make_music_dir

[ -n "$FONT" ] && configure_console "$FONT"

cat <<EOF

✓ Nébula TTY lista.

  · ejecuta:       $BIN
  · dependencias:  sudo apt install git cmus brightnessctl
  · accesibilidad: F2 → Accesibilidad
  · desinstalar:   $0 --uninstall

EOF
