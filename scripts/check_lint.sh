#!/usr/bin/env bash
set -euo pipefail

cargo clippy --workspace --all-targets --locked -- -D warnings
semgrep scan --config .semgrep --error .
