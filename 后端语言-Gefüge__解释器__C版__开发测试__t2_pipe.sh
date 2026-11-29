#!/bin/bash
# T2: 管道 REPL
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

out=$(printf '1+2\n:beenden\n' | 可执行程序/gefuege-c 2>&1); check "表达式求值" "3" "$out"
out=$(printf 'wert x := 5\nx*3\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1); check "变量跨行保留" "15" "$out"
out=$(printf 'verfahren Q [n :: Ganzzahl] ergibt Ganzzahl {\n ergebnis n*n\n}\nQ[7]\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1)
check "会话内定义过程" "49" "$out"
out=$(printf 'gefüge P { a :: Ganzzahl }\nP { a: 9 }\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1)
check "会话内定义结构并构造" "P{a: 9}" "$out"
out=$(printf ':variablen\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1); check "空环境提示" "  (keine Variablen)" "$out"
out=$(printf 'wert y := 3\n:variablen\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | grep -c 'y = 3'); check "变量列表" "1" "$out"
out=$(printf ':laden 示例/nativ/fakultaet.gef\n:werke\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | grep -c 'Haupt'); check "载入项目并列出 werk" "1" "$out"
out=$(printf ':laden 示例/nativ/fakultaet.gef\n:werk Haupt\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1); check "执行载入的 werk" "3628800" "$out"
out=$(printf 'wert x := 1\n:zuruecksetzen\n:variablen\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1); check ":zuruecksetzen 清空" "  (keine Variablen)" "$out"
out=$(printf ':version\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | grep -c '0.3.0'); check ":version" "1" "$out"
echo "T2: $pass bestanden, $fail fehlgeschlagen"
