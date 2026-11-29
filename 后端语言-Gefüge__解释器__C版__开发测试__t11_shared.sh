#!/bin/bash
# T11: 服务进程与命令行进程共用同一个数据文件
HIER="$(cd "$(dirname "$0")" && pwd)"
WURZEL="$(cd "$HIER/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
H=示例/lagerverwaltung/hintergrund/hauptwerk.gef
PORT=7899
BASE="http://127.0.0.1:$PORT"
D=/tmp/gefuege-itest/shared.json
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }
login() {
  cat > /tmp/gefuege-itest/login.json <<EOF
{"protokoll":1,"schnittstelle":"Lagerdienst","zugang":"Anmelden","parameter":{"benutzer":"admin","kennwort":"gefuege2026"}}
EOF
  curl -s -X POST "$BASE/aufruf" -H 'Content-Type: application/json' \
    --data-binary @/tmp/gefuege-itest/login.json \
    | python3 -c 'import json,sys; print(json.load(sys.stdin).get("daten",""))'
}
anlegen() { # nummer
  printf '%s' "{\"protokoll\":1,\"schnittstelle\":\"Lagerdienst\",\"zugang\":\"WareAnlegen\",\"parameter\":{\"nummer\":\"$1\",\"bezeichnung\":\"x\",\"bestand\":1,\"mindestbestand\":0,\"preis\":\"1,0\"},\"sitzung\":\"$2\"}" > /tmp/gefuege-itest/req.json
  curl -s -X POST "$BASE/aufruf" -H 'Content-Type: application/json' \
    --data-binary @/tmp/gefuege-itest/req.json
}
zaehle() { python3 -c "
import json, re
d=json.load(open('$D'))
nums=[x['_daten']['nummer'] for x in d['Ware']]
print(sum(1 for n in nums if re.fullmatch(r'$1-([1-9]|10)', n)))"; }

pkill -f "gefuege-c dienst" 2>/dev/null; sleep 0.4
rm -f "$D" "$D.lock"
可执行程序/gefuege-c dienst $H --adresse 127.0.0.1:$PORT --daten "$D" >/dev/null 2>&1 &
SVC=$!
sleep 1.3
T=$(login)

check "服务可写" "1" "$(anlegen SRV-0 "$T" | grep -c '"ok":true')"
可执行程序/gefuege-c $H --dienst Lagerdienst --zugang WareAnlegen --argument nummer=CLI-0 \
  --argument bezeichnung=x --argument bestand=1 --argument mindestbestand=0 \
  --argument preis=1,0 --anmelden admin:gefuege2026 --daten "$D" >/dev/null 2>&1
check "CLI 写入后文件里有 CLI-0" "1" "$(python3 -c "
import json
d=json.load(open('$D'))
print(1 if any(x['_daten']['nummer']=='CLI-0' for x in d['Ware']) else 0)")"

check "服务再写不会覆盖 CLI 记录" "1" "$(anlegen SRV-1 "$T" | grep -c '"ok":true')"
check "CLI-0 仍存在" "1" "$(python3 -c "
import json
d=json.load(open('$D'))
print(1 if any(x['_daten']['nummer']=='CLI-0' for x in d['Ware']) else 0)")"
printf '%s' "{\"protokoll\":1,\"schnittstelle\":\"Lagerdienst\",\"zugang\":\"Warenliste\",\"parameter\":{\"suchwort\":\"CLI-0\"},\"sitzung\":\"$T\"}" > /tmp/gefuege-itest/read.json
LESE=$(curl -s -X POST "$BASE/aufruf" -H 'Content-Type: application/json' --data-binary @/tmp/gefuege-itest/read.json)
case "$LESE" in
  *CLI-0*) check "服务能读到 CLI 记录" "1" "1" ;;
  *)       check "服务能读到 CLI 记录" "1" "0" ;;
esac

# 交替 10 轮
for i in $(seq 1 10); do
  anlegen "SRV-$i" "$T" >/dev/null
  可执行程序/gefuege-c $H --dienst Lagerdienst --zugang WareAnlegen --argument nummer="CLI-$i" \
    --argument bezeichnung=x --argument bestand=1 --argument mindestbestand=0 \
    --argument preis=1,0 --anmelden admin:gefuege2026 --daten "$D" >/dev/null 2>&1
done
check "服务 10 轮全保留" "10" "$(zaehle SRV)"
check "CLI 10 轮全保留" "10" "$(zaehle CLI)"

kill $SVC 2>/dev/null; sleep 0.5
# 服务停止后 CLI 仍能继续写
可执行程序/gefuege-c $H --dienst Lagerdienst --zugang WareAnlegen --argument nummer=CLI-99 \
  --argument bezeichnung=x --argument bestand=1 --argument mindestbestand=0 \
  --argument preis=1,0 --anmelden admin:gefuege2026 --daten "$D" >/dev/null 2>&1
check "服务停止后 CLI 仍可写" "1" "$(python3 -c "
import json
d=json.load(open('$D'))
print(1 if any(x['_daten']['nummer']=='CLI-99' for x in d['Ware']) else 0)")"

pkill -f "gefuege-c dienst" 2>/dev/null
echo "T11: $pass bestanden, $fail fehlgeschlagen"
