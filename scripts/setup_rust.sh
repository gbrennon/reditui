#!/usr/bin/env bash
set -euo pipefail

if (( $# != 0 )); then
  printf 'Usage: %s\n' "$0" >&2
  exit 2
fi

cargo_home="${CARGO_HOME:-$HOME/.cargo}"
cargo_bin="$cargo_home/bin"
export PATH="$cargo_bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
  if ! command -v curl >/dev/null 2>&1; then
    printf 'ERROR: curl is required to install rustup.\n' >&2
    exit 1
  fi

  rustup_installer="$(mktemp)"
  trap 'rm -f "$rustup_installer"' EXIT
  curl -fsSL --proto '=https' --tlsv1.2 \
    https://sh.rustup.rs \
    -o "$rustup_installer"
  sh "$rustup_installer" -y --default-toolchain stable --profile minimal
fi

if ! command -v rustup >/dev/null 2>&1; then
  printf 'ERROR: rustup installation did not provide rustup on PATH.\n' >&2
  exit 1
fi

if [[ -n "${GITHUB_PATH:-}" ]]; then
  printf '%s\n' "$cargo_bin" >> "$GITHUB_PATH"
fi

rustup toolchain install stable --profile minimal --no-self-update
rustup update stable
rustup component add --toolchain stable rustfmt clippy
rustup default stable
