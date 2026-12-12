#!/usr/bin/env bash
# ── Nébula TTY · utilidades comunes de los instaladores ────────────────────
# Se carga con:  . "$HERE/scripts/lib.sh"
# No ejecuta nada por sí sola.

set -euo pipefail

BIN="nebula-tty"
GITHUB_REPO="L3IB0R/nebula-tty"
RELEASE_URL="${NEBULA_RELEASE_URL:-https://github.com/$GITHUB_REPO/releases/latest/download}"

# El usuario real, aunque el script se ejecute con sudo/su.
REAL_USER="${SUDO_USER:-$(id -un)}"
REAL_HOME="$(getent passwd "$REAL_USER" | cut -d: -f6)"
[ -n "$REAL_HOME" ] || REAL_HOME="$HOME"

say()  { printf '› %s\n' "$*"; }
ok()   { printf '✓ %s\n' "$*"; }
warn() { printf '· %s\n' "$*" >&2; }
die()  { printf '✗ %s\n' "$*" >&2; exit 1; }

# Ejecuta como root: directo, con sudo o con su.
as_root() {
  if [ "$(id -u)" -eq 0 ]; then
    "$@"
  elif command -v sudo >/dev/null 2>&1; then
    sudo "$@"
  else
    su -c "$(printf '%q ' "$@")"
  fi
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || die "falta «$1»: instálalo y vuelve a intentarlo"
}

# Nombre del binario publicado para esta arquitectura.
arch_asset() {
  case "$(uname -m)" in
    i386|i486|i586|i686|x86) echo "i686-unknown-linux-musl" ;;
    x86_64|amd64)           echo "x86_64-unknown-linux-musl" ;;
    aarch64|arm64)          echo "aarch64-unknown-linux-musl" ;;
    *) die "arquitectura no soportada: $(uname -m)" ;;
  esac
}

# Descarga el binario precompilado del último release a $1.
fetch_binary() {
  local dest="$1"
  local asset="$BIN-$(arch_asset)"
  need_cmd curl
  say "descargando $asset"
  if ! curl -fL --retry 3 --connect-timeout 15 -o "$dest" "$RELEASE_URL/$asset"; then
    die "no pude descargar el binario.
    · ¿existe ya un release con $asset?
    · o pásalo a mano:  $0 --bin /ruta/a/nebula-tty"
  fi
  chmod 755 "$dest"
}

# Elige el binario: --bin, el compilado del repo o el release.
pick_binary() {
  if [ -n "${1:-}" ]; then
    [ -x "$1" ] || die "no es ejecutable: $1"
    echo "$1"
  elif [ -x "$HERE/target/release/$BIN" ]; then
    echo "$HERE/target/release/$BIN"
  else
    local tmp
    tmp="$(mktemp)"
    fetch_binary "$tmp"
    echo "$tmp"
  fi
}

install_binary() {
  local src="$1" dest="$2"
  if [ "$dest" = "/usr/local/bin" ]; then
    as_root install -d "$dest"
    as_root install -m 755 "$src" "$dest/$BIN"
  else
    mkdir -p "$dest"
    install -m 755 "$src" "$dest/$BIN"
  fi
  ok "instalada en $dest/$BIN"
}

uninstall_binary() {
  as_root rm -f "/usr/local/bin/$BIN" "$REAL_HOME/.local/bin/$BIN"
  ok "Nébula TTY desinstalada (tu config en ~/.config/nebula-tty se queda)"
}

# Carpeta de descargas musicales del usuario real.
make_music_dir() {
  local music="${XDG_MUSIC_DIR:-}"
  if [ -z "$music" ] && [ -f "$REAL_HOME/.config/user-dirs.dirs" ]; then
    # shellcheck disable=SC1090
    music="$(. "$REAL_HOME/.config/user-dirs.dirs" 2>/dev/null; echo "${XDG_MUSIC_DIR:-}")"
  fi
  music="${music:-$REAL_HOME/Música}"
  if [ "$(id -u)" -eq 0 ] && [ "$REAL_USER" != "root" ]; then
    install -d -o "$REAL_USER" -g "$(id -gn "$REAL_USER")" "$music/Nébula"
  else
    mkdir -p "$music/Nébula"
  fi
  ok "carpeta musical: $music/Nébula"
}

# Fuente de consola: normal (8x16) o grande (12x24).
configure_console() {
  local size="${1:-}"
  [ -n "$size" ] || return 0
  command -v setupcon >/dev/null 2>&1 || {
    warn "setupcon no está (instala console-setup); no toco la fuente"
    return 0
  }
  local f="/etc/default/console-setup"
  local fs="8x16"
  [ "$size" = "grande" ] && fs="12x24"
  as_root test -f "$f" && as_root cp -n "$f" "$f.nebula.bak" 2>/dev/null || true
  if as_root test -f "$f"; then
    as_root sed -i "s/^FONTSIZE=.*/FONTSIZE=\"$fs\"/" "$f"
    as_root sed -i 's/^FONTFACE=.*/FONTFACE="Terminus"/' "$f"
    as_root grep -q '^FONTSIZE=' "$f" || \
      printf 'FONTSIZE="%s"\n' "$fs" | as_root tee -a "$f" >/dev/null
  else
    printf 'CHARMAP="UTF-8"\nCODESET="Lat15"\nFONTFACE="Terminus"\nFONTSIZE="%s"\n' "$fs" \
      | as_root tee "$f" >/dev/null
  fi
  if as_root setupcon; then
    ok "consola configurada con fuente $fs"
  else
    warn "setupcon falló: revisa $f (hay copia en $f.nebula.bak)"
  fi
}

# Teclado de consola en español (opcional).
configure_keyboard_es() {
  local f="/etc/default/keyboard"
  if as_root test -f "$f"; then
    as_root cp -n "$f" "$f.nebula.bak" 2>/dev/null || true
    as_root sed -i 's/^XKBLAYOUT=.*/XKBLAYOUT="es"/' "$f"
    command -v setupcon >/dev/null 2>&1 && as_root setupcon || true
    ok "teclado de consola en español"
  else
    warn "no existe $f; configura el teclado a mano"
  fi
}

common_help() {
  cat <<EOF
Uso: $1 [opciones]

  --bin RUTA        instalar un binario concreto (por defecto: release)
  --user            instalar en ~/.local/bin (sin root)
  --font normal|grande
                    fuente de consola (accesibilidad; sólo consola de texto)
  --teclado es      teclado de consola en español
  --uninstall       desinstalar
  -h, --help        esta ayuda

Sin --bin se descarga el binario precompilado del release de GitHub:
  $RELEASE_URL
EOF
}
