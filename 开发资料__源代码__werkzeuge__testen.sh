#!/usr/bin/env bash
# Führt Unit-, Integrations- und Sprachprüfungen aus.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
cargo test
cargo build
./ziel/debug/gefuege testen beispiele/lagerverwaltung/pruefungen
./ziel/debug/gestalt testen beispiele/lagerverwaltung/pruefungen
