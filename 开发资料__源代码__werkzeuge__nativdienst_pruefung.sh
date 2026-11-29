#!/usr/bin/env bash
# Baut und prüft den nativen JSON-HTTP-Dienst (Ganzzahl und Schrift).
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_HOME="${CARGO_HOME:-$PWD/.cargoheim}"
cargo build
cargo build --release -p gefuege-laufzeit
./ziel/debug/gefuege nativ-dienst \
  beispiele/nativdienst/rechner.gef --dienst Rechner --port 7891 \
  -o /tmp/gefuege-nativdienst
/tmp/gefuege-nativdienst >/tmp/gefuege-nativdienst.log 2>&1 &
PID=$!
trap 'kill "$PID" 2>/dev/null || true' EXIT
sleep 1
SUMME=$(curl -s -X POST 'http://127.0.0.1:7891/aufruf' \
  -H 'Content-Type: application/json' \
  -d '{"zugang":"Summe","parameter":{"a":20,"b":22}}')
PRODUKT=$(curl -s -X POST 'http://127.0.0.1:7891/aufruf' \
  -H 'Content-Type: application/json' \
  -d '{"zugang":"Produkt","parameter":{"a":6,"b":7}}')
HALLO=$(curl -s -X POST 'http://127.0.0.1:7891/aufruf' \
  -H 'Content-Type: application/json' \
  -d '{"zugang":"Hallo","parameter":{"vorname":"Ada","nachname":"Lovelace"}}')
if [ "$SUMME" != '{"ok":true,"daten":42}' ]; then echo "Summe falsch: $SUMME" >&2; exit 1; fi
if [ "$PRODUKT" != '{"ok":true,"daten":42}' ]; then echo "Produkt falsch: $PRODUKT" >&2; exit 1; fi
if [ "$HALLO" != '{"ok":true,"daten":"Hallo, Ada Lovelace!"}' ]; then echo "Hallo falsch: $HALLO" >&2; exit 1; fi
file /tmp/gefuege-nativdienst
echo "Nativer JSON-Dienst: Summe=$SUMME Produkt=$PRODUKT Hallo=$HALLO"
