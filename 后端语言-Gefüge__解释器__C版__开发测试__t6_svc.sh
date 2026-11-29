#!/bin/bash
# T6: 服务访问的命令行交互
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
H=示例/lagerverwaltung/hintergrund/hauptwerk.gef
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

TOKEN=$(可执行程序/gefuege-c $H --werk Initialisieren --dienst Lagerdienst --zugang Anmelden --argument benutzer=admin --argument kennwort=gefuege2026 2>/dev/null | tail -1)
check "登录返回 64 位令牌" "64" "${#TOKEN}"

out=$(可执行程序/gefuege-c $H --werk Initialisieren --dienst Lagerdienst --zugang Anmelden --argument benutzer=admin --argument kennwort=falsch 2>&1 | grep -c "Benutzer oder Kennwort")
check "错误密码被拒" "1" "$out"

out=$(可执行程序/gefuege-c $H --dienst Lagerdienst --zugang Warenliste --argument suchwort=M6 --anmelden admin:gefuege2026 2>&1 | grep -c "Schraube M6")
check "--anmelden 后可访问" "1" "$out"

out=$(可执行程序/gefuege-c $H --dienst Lagerdienst --zugang Warenliste --argument suchwort=M6 2>&1 | grep -c "berechtigung.anmeldung")
check "未登录被拒" "1" "$out"

out=$(可执行程序/gefuege-c $H --dienst Lagerdienst --zugang Anmelden --argument benutzer=admin 2>&1 | grep -c "benötigt\|fehlt\|Argument")
check "缺参数报错" "1" "$out"

# 结构化返回值
out=$(可执行程序/gefuege-c $H --dienst Lagerdienst --zugang WareAnlegen --argument nummer=Q-1 --argument bezeichnung=Test --argument bestand=2 --argument mindestbestand=1 --argument preis=3,75 --anmelden admin:gefuege2026 2>&1 | tail -1)
echo "$out" | grep -q "preis: 3,75" && check "Decimal 参数与返回值" "1" "1" || check "Decimal 参数与返回值" "1" "0"

# --daten 持久化
rm -f /tmp/gefuege-itest/lager.json
可执行程序/gefuege-c $H --werk Initialisieren --daten /tmp/gefuege-itest/lager.json >/dev/null 2>&1
[ -s /tmp/gefuege-itest/lager.json ] && check "--daten 写出文件" "1" "1" || check "--daten 写出文件" "1" "0"
out=$(可执行程序/gefuege-c $H --dienst Lagerdienst --zugang Warenliste --argument suchwort=A-1001 --anmelden admin:gefuege2026 --daten /tmp/gefuege-itest/lager.json 2>&1 | grep -c "A-1001")
check "--daten 读回数据" "1" "$out"

echo "T6: $pass bestanden, $fail fehlgeschlagen"
