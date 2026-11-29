#!/usr/bin/env bash
# Startet einen echten Gefüge-Dienst mit frischer SQLite-Datenbank und führt die
# Ende-zu-Ende-Prüfungen der Gestalt-Oberfläche aus.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
DB="$(mktemp -t gefuege-e2e).db"
rm -f "$DB" "$DB-shm" "$DB-wal"
cargo build
./ziel/debug/gefuege ausführen \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank "$DB"
./ziel/debug/gefuege dienst \
  beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --datenbank "$DB" --adresse 127.0.0.1:7878 >/tmp/gefuege-e2e-dienst.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true; rm -f "$DB" "$DB-shm" "$DB-wal"' EXIT
sleep 1
cargo test -p gestalt --test lager_e2e -- --ignored --nocapture
