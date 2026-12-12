#!/usr/bin/env bash
# ── Nébula TTY · instalador para Arch Linux y derivados ───────────────────
# Tercer objetivo, no prioritario. En Arch de 32 bits (archlinux32) el
# binario i686 se descarga igual.
#
#   ./install-arch.sh                instala en /usr/local/bin
#   ./install-arch.sh --user        instala en ~/.local/bin
#   ./install-arch.sh --font grande
#   ./install-arch.sh --uninstall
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

say "Arch Linux detectado ($(uname -m))"
[ "$DEST" = "/usr/local/bin" ] && as_root true

SRC="$(pick_binary "$BIN_SRC")"
install_binary "$SRC" "$DEST"
make_music_dir

# Fuente de consola en Arch: /etc/vconsole.conf
if [ -n "$FONT" ]; then
  f="/etc/vconsole.conf"
  as_root test -f "$f" && as_root cp -n "$f" "$f.nebula.bak" 2>/dev/null || true
  case "$FONT" in
    normal) font="Lat2-Terminus16" ;;
    grande) font="ter-124n" ;;  # 12x24 (paquete terminus-font)
    *) die "--font acepta «normal» o «grande»" ;;
  esac
  if as_root grep -q '^FONT=' "$f" 2>/dev/null; then
    as_root sed -i "s/^FONT=.*/FONT=$font/" "$f"
  else
    printf 'FONT=%s\n' "$font" | as_root tee -a "$f" >/dev/null
  fi
  ok "fuente de consola: $font (revisa $f)"
fi

cat <<EOF

✓ Nébula TTY lista.

  · ejecuta:       $BIN
  · dependencias:  sudo pacman -S git cmus brightnessctl
  · accesibilidad: F2 → Accesibilidad
  · desinstalar:   $0 --uninstall

EOF
