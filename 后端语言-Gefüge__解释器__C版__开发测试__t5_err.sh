#!/bin/bash
# T5: 错误处理与退出码
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

可执行程序/gefuege-c /nicht/vorhanden.gef >/dev/null 2>/tmp/gefuege-itest/e1; check "文件不存在退出码" "2" "$?"
grep -q "modul.nicht_gefunden" /tmp/gefuege-itest/e1 && check "文件不存在诊断" "1" "1" || check "文件不存在诊断" "1" "0"

可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 1 + } }' >/dev/null 2>/tmp/gefuege-itest/e2; check "语法错误退出码" "2" "$?"
grep -q "satz.ausdruck_erwartet" /tmp/gefuege-itest/e2 && check "语法错误代码" "1" "1" || check "语法错误代码" "1" "0"

可执行程序/gefuege-c --code 'werk X { beginn { wirf „kaputt“ } }' >/dev/null 2>/tmp/gefuege-itest/e3; check "运行时错误退出码" "1" "$?"
grep -q "anwendung.fehler" /tmp/gefuege-itest/e3 && check "运行时错误代码" "1" "1" || check "运行时错误代码" "1" "0"

可执行程序/gefuege-c unbekannter-befehl >/dev/null 2>/tmp/gefuege-itest/e4; check "未知子命令退出码" "2" "$?"
可执行程序/gefuege-c >/dev/null 2>/tmp/gefuege-itest/e5 </dev/null; check "无参数无 tty 退出码" "0" "$?"

可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --dienst Lagerdienst --zugang Warenliste --argument suchwort=x >/dev/null 2>/tmp/gefuege-itest/e6
check "需要登录的调用退出码" "1" "$?"
grep -q "berechtigung.anmeldung" /tmp/gefuege-itest/e6 && check "登录错误代码" "1" "1" || check "登录错误代码" "1" "0"

可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --werk Initialisieren --dienst Lagerdienst --zugang WareAnlegen --argument nummer= --argument bezeichnung=x --argument bestand=1 --argument mindestbestand=0 --argument preis=1,0 --anmelden admin:gefuege2026 >/dev/null 2>/tmp/gefuege-itest/e7
grep -q "Artikelnummer" /tmp/gefuege-itest/e7 && check "业务校验错误" "1" "1" || check "业务校验错误" "1" "0"
# 类型错误的参数应被拒绝
可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --dienst Lagerdienst --zugang WareAnlegen --argument nummer=Z --argument bezeichnung=x --argument bestand=abc --argument mindestbestand=0 --argument preis=1,0 --anmelden admin:gefuege2026 >/dev/null 2>/tmp/gefuege-itest/e8
可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --werk Initialisieren --dienst Lagerdienst --zugang WareAnlegen --argument nummer=Z --argument bezeichnung=x --argument bestand=abc --argument mindestbestand=0 --argument preis=1,0 --anmelden admin:gefuege2026 >/dev/null 2>/tmp/gefuege-itest/e8
grep -q "Ganzzahl erwartet" /tmp/gefuege-itest/e8 && check "参数类型校验" "1" "1" || check "参数类型校验" "1" "0"

# 诊断格式：datei:zeile:spalte: fehler[code]: text
grep -qE "^[^:]+:[0-9]+:[0-9]+: fehler\[[a-z._]+\]: " /tmp/gefuege-itest/e2 && check "诊断格式" "1" "1" || check "诊断格式" "1" "0"

echo "T5: $pass bestanden, $fail fehlgeschlagen"
