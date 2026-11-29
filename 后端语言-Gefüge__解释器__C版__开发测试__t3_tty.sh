#!/bin/bash
# T3: 交互提示分支
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

echo "  说明：沙箱内 openpty 返回 EPERM，无法创建真实 TTY；"
echo "        改用 GEFUEGE_GUI=1，它让 REPL 走与原生窗口相同的横幅/提示符分支。"

out=$(printf '2+3\n:beenden\n' | GEFUEGE_GUI=1 可执行程序/gefuege-c 2>&1)
check "横幅显示" "1" "$(echo "$out" | grep -c '交互式解释器')"
check "提示符出现次数" "2" "$(echo "$out" | grep -c 'gefüge>')"
check "结果出现在提示行" "1" "$(echo "$out" | grep -c 'gefüge> 5')"

# 无 GEFUEGE_GUI 时不应打印横幅（纯脚本模式）
out2=$(printf '2+3\n:beenden\n' | 可执行程序/gefuege-c 2>&1)
check "脚本模式无横幅" "5" "$out2"

# 多行续行提示
out3=$(printf 'verfahren Q [n :: Ganzzahl] ergibt Ganzzahl {\n ergebnis n*n\n}\nQ[7]\n:beenden\n' | GEFUEGE_GUI=1 可执行程序/gefuege-c 2>&1)
check "续行提示符" "1" "$(echo "$out3" | grep -c '       … ')"
check "续行后仍可求值" "1" "$(echo "$out3" | grep -c 'gefüge> 49')"

echo "$out" | sed 's/^/    | /'
echo "T3: $pass bestanden, $fail fehlgeschlagen"
