#!/usr/bin/env bash
set -euo pipefail
SHELL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$SHELL_DIR"
cargo tauri dev
