#!/usr/bin/env bash
# Baut die Werkzeugkette mit einem lokalen Cargo-Zwischenspeicher.
# Dadurch funktioniert der Build auch in eingeschränkten Sandboxes.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
cargo build --release "$@"
