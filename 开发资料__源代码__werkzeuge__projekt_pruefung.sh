#!/usr/bin/env bash
# Startet das Projektbüro und prüft Aufgaben, Versionen, Freigabe und Gantt.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
DB="$(mktemp -t gefuege-projekt).db"
rm -f "$DB" "$DB-shm" "$DB-wal"
cargo build
./ziel/debug/gefuege ausführen \
  beispiele/projektbuero/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank "$DB"
./ziel/debug/gefuege dienst \
  beispiele/projektbuero/hintergrund/hauptwerk.gef \
  --datenbank "$DB" --adresse 127.0.0.1:7882 >/tmp/gefuege-projekt-dienst.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true; rm -f "$DB" "$DB-shm" "$DB-wal"' EXIT
sleep 1
PROJEKT_TEST_DIENST=http://127.0.0.1:7882 \
  cargo test -p gestalt --test projekt_e2e -- --ignored --nocapture
