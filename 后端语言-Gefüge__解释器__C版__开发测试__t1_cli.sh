#!/bin/bash
# T1: CLI 参数执行
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { # name expected actual
  if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi
}
out=$(可执行程序/gefuege-c 示例/nativ/fakultaet.gef 2>&1); check "文件执行 fakultaet" "3628800" "$out"
out=$(可执行程序/gefuege-c 示例/lagerverwaltung/pruefungen/rechnung.gef 2>&1); check "十进制 rechnung" "37,50" "$out"
out=$(可执行程序/gefuege-c 示例/lagerverwaltung/pruefungen/importe.gef 2>&1); check "导入 importe" "81" "$out"
out=$(可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --werk Initialisieren 2>&1 | head -1)
check "指定 --werk" "Standardkonten angelegt." "$out"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 6 * 7 } }' 2>&1); check "--code 片段" "42" "$out"
out=$(可执行程序/gefuege-c 示例/nativ/fakultaet.gef --stumm 2>&1); check "--stumm 静默" "" "$out"
out=$(可执行程序/gefuege-c prüfen 示例/nativ/fakultaet.gef 2>&1 | cut -d' ' -f1)
check "prüfen 子命令" "prüfung" "$out"
echo "T1: $pass bestanden, $fail fehlgeschlagen"
