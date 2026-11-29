#!/usr/bin/env bash
# Startet den Gerätemonitor, einen .gef-Simulator und prüft die echte Oberfläche.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
DB="$(mktemp -t gefuege-geraete).db"
rm -f "$DB" "$DB-shm" "$DB-wal"
cargo build
./ziel/debug/gefuege ausführen \
  beispiele/geraetemonitor/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank "$DB"
./ziel/debug/gefuege dienst \
  beispiele/geraetemonitor/hintergrund/hauptwerk.gef \
  --datenbank "$DB" --adresse 127.0.0.1:7880 >/tmp/gefuege-geraete-dienst.log 2>&1 &
DPID=$!
./ziel/debug/gefuege ausführen \
  beispiele/geraetemonitor/hintergrund/simulator.gef >/tmp/gefuege-simulator.log 2>&1 &
SPID=$!
trap 'kill "$DPID" "$SPID" 2>/dev/null || true; rm -f "$DB" "$DB-shm" "$DB-wal"' EXIT
sleep 3
GERAET_TEST_DIENST=http://127.0.0.1:7880 \
  cargo test -p gestalt --test geraet_e2e -- --ignored --nocapture
