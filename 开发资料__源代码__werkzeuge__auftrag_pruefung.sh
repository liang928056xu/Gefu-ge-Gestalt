#!/usr/bin/env bash
# Startet die Auftragsverwaltung mit frischer SQLite-Datenbank und prüft
# Zustandsübergänge, Versionskonflikt und Rollenverweigerung über die echte Oberfläche.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
DB="$(mktemp -t gefuege-auftrag).db"
rm -f "$DB" "$DB-shm" "$DB-wal"
cargo build
./ziel/debug/gefuege ausführen \
  beispiele/auftragsverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank "$DB"
./ziel/debug/gefuege dienst \
  beispiele/auftragsverwaltung/hintergrund/hauptwerk.gef \
  --datenbank "$DB" --adresse 127.0.0.1:7879 >/tmp/gefuege-auftrag-dienst.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true; rm -f "$DB" "$DB-shm" "$DB-wal"' EXIT
sleep 1
AUFTRAG_TEST_DIENST=http://127.0.0.1:7879 \
  cargo test -p gestalt --test auftrag_e2e -- --ignored --nocapture
