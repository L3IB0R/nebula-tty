#!/usr/bin/env bash
# ── Nébula TTY · binario i686 (32 bits) estático ─────────────────────────
# Para la HP Mini 110 y cualquier antiX/Ubuntu de 32 bits. Usa musl y el
# linker que trae Rust (rust-lld), así no hace falta gcc-multilib ni una
# glibc vieja en la máquina destino.
#
#   ./scripts/build-i686.sh             compila en release
#   ./scripts/build-i686.sh --debug     compila en debug
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$HERE"

TARGET="i686-unknown-linux-musl"
PROFILE="--release"
[ "${1:-}" = "--debug" ] && PROFILE=""

rustup target add "$TARGET" >/dev/null
LLD="$(find "$(rustc --print sysroot)" -name rust-lld -type f | head -1)"
[ -x "$LLD" ] || { echo "✗ no encuentro rust-lld" >&2; exit 1; }

echo "› compilando $TARGET…"
CARGO_TARGET_I686_UNKNOWN_LINUX_MUSL_LINKER="$LLD" \
  RUSTFLAGS="-C link-self-contained=yes" \
  cargo build $PROFILE --target "$TARGET"

OUT="target/$TARGET/$( [ -n "$PROFILE" ] && echo release || echo debug )/nebula-tty"
echo "✓ listo: $OUT"
file "$OUT"
