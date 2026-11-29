#!/usr/bin/env bash
# Startet die Datenanalyse mit frischer SQLite-Datenbank und prüft die Oberfläche.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
DB="$(mktemp -t gefuege-analyse).db"
rm -f "$DB" "$DB-shm" "$DB-wal"
cargo build
./ziel/debug/gefuege ausführen \
  beispiele/datenanalyse/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank "$DB"
./ziel/debug/gefuege dienst \
  beispiele/datenanalyse/hintergrund/hauptwerk.gef \
  --datenbank "$DB" --adresse 127.0.0.1:7881 >/tmp/gefuege-analyse-dienst.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true; rm -f "$DB" "$DB-shm" "$DB-wal"' EXIT
sleep 1
ANALYSE_TEST_DIENST=http://127.0.0.1:7881 \
  cargo test -p gestalt --test analyse_e2e -- --ignored --nocapture
