#!/usr/bin/env bash
# ── Nébula TTY · diagnóstico para la máquina destino ──────────────────────
# Ejecútalo en la laptop vieja (antiX Core) cuando algo falle y pega la
# salida completa. No modifica nada.
#
#   ./scripts/diagnostico.sh
set -uo pipefail

sep() { printf '\n── %s ─────────────────────────────────────\n' "$*"; }
val() { printf '%-22s %s\n' "$1:" "${2:-—}"; }

sep "sistema"
val "fecha" "$(date 2>/dev/null)"
val "kernel" "$(uname -srm 2>/dev/null)"
val "arquitectura" "$(uname -m 2>/dev/null)"
val "os-release" "$( [ -f /etc/os-release ] && . /etc/os-release && echo "${PRETTY_NAME:-?}" || echo '?')"
val "init (PID 1)" "$(cat /proc/1/comm 2>/dev/null)"
val "systemd" "$( [ -d /run/systemd/system ] && echo sí || echo no)"
val "memoria" "$(free -h 2>/dev/null | awk 'NR==2 {print $2 " total · " $7 " disponible"}')"
val "cpu" "$(LC_ALL=C lscpu 2>/dev/null | awk -F: '/Model name/ {gsub(/^ +/,"",$2); print $2; exit}')"
val "núcleos" "$(nproc 2>/dev/null)"

sep "terminal"
val "TERM" "${TERM:-}"
val "tty" "$(tty 2>/dev/null)"
val "tamaño" "$(stty size 2>/dev/null)"
val "COLORTERM" "${COLORTERM:-}"
val "LANG" "${LANG:-}"
val "consola-setup" "$(grep -hE '^(CHARMAP|CODESET|FONTFACE|FONTSIZE)=' /etc/default/console-setup 2>/dev/null | tr '\n' ' ')"
val "teclado" "$(grep -hE '^XKBLAYOUT=' /etc/default/keyboard 2>/dev/null)"
val "vconsole" "$(grep -hE '^(KEYMAP|FONT)=' /etc/vconsole.conf 2>/dev/null | tr '\n' ' ')"

sep "red"
val "gestor" "$(command -v nmcli >/dev/null && echo nmcli || true)$(command -v connmanctl >/dev/null && echo ' connmanctl' || true)$(command -v wicd-cli >/dev/null && echo ' wicd-cli' || true)$(command -v wicd-client >/dev/null && echo ' wicd-client' || true)"
(ip -brief addr 2>/dev/null || ifconfig 2>/dev/null) | sed 's/^/  /'
printf '  ruta: '; ip route show default 2>/dev/null | head -1

sep "herramientas"
for c in git curl apt dpkg service systemctl cmus cliamp brightnessctl ss ip setfont setupcon; do
  printf '  %-14s %s\n' "$c" "$(command -v "$c" 2>/dev/null || echo '—')"
done

sep "nébula"
BIN="$(command -v nebula-tty 2>/dev/null || true)"
val "binario" "${BIN:-no instalado}"
if [ -n "$BIN" ]; then
  val "versión" "$("$BIN" --version 2>&1)"
  val "fichero" "$(file -b "$BIN" 2>/dev/null)"
  val "enlace" "$(ldd "$BIN" 2>&1 | head -3 | tr '\n' ' ')"
fi
val "config" "$( [ -f "$HOME/.config/nebula-tty/config.toml" ] && echo "$HOME/.config/nebula-tty/config.toml" || echo 'sin config todavía')"
val "paquete" "$(dpkg -l 2>/dev/null | awk '$2 ~ /nebula/ {print $2 " " $3}' | head -3)"

sep "fin del diagnóstico"
