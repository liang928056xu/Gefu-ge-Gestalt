#!/bin/bash
# T4: 多行输入与续行
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

# 字符串内换行应原样保留（两行输出）
out=$(printf '„ab\ncd“\n:beenden\n' | 可执行程序/gefuege-c 2>&1)
check "字符串内换行保留" "2" "$(echo "$out" | wc -l | tr -d ' ')"
check "字符串第一行" "ab" "$(echo "$out" | sed -n 1p)"
check "字符串第二行" "cd" "$(echo "$out" | sed -n 2p)"

# 括号跨行
out=$(printf '((1+2)\n*(3+4))\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | head -1)
check "括号跨行" "21" "$out"

# 多行过程定义 + 调用
out=$(printf 'verfahren F [n :: Ganzzahl] ergibt Ganzzahl {\n\n    wenn n <= 1 {\n        ergebnis 1\n    }\n    ergebnis n * F[n-1]\n}\nF[5]\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1)
check "多行过程定义并调用" "120" "$out"

# 块注释跨行
out=$(printf '/* a\nb */\n6+6\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1)
check "块注释跨行" "12" "$out"

out=$(printf '// kommentar\n1+1\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | head -1)
check "行注释忽略" "2" "$out"

out=$(printf '\n\n\n7*7\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | head -1)
check "空行跳过" "49" "$out"

echo "T4: $pass bestanden, $fail fehlgeschlagen"
