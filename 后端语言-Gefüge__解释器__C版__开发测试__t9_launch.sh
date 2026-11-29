#!/bin/bash
# T9: 启动方式（Finder 双击 / 文件关联 / 无终端启动）
WURZEL="$(cd "$(dirname "$0")/../../../.." && pwd)"
cd "$WURZEL"
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }
clearall() { pkill -f "gefuege-gui|gefuege-c --interaktiv" 2>/dev/null; sleep 0.5; }

echo "[A] .app 双击"
clearall; open -b de.gefuege.c-deuter; sleep 2.2
check "窗口出现" "1" "$(/tmp/fensterid | grep -c '交互式会话')"
check "解释器子进程" "1" "$(pgrep -f 'gefuege-c --interaktiv' | wc -l | tr -d ' ')"

echo "[B] Finder 用 app 打开 .gef"
clearall; open -a "Gefüge C" "$PWD/示例/nativ/fakultaet.gef"; sleep 2.5
WIN=$(/tmp/fensterid | awk -F'\t' 'NR==1{print $1}')
screencapture -x -l "$WIN" /tmp/gefuege-itest/gui-doc.png 2>/dev/null
res=$(python3 -c "
from PIL import Image
im=Image.open('/tmp/gefuege-itest/gui-doc.png').convert('L')
# 载入成功时输出区会出现 'geladen' 文本行，白像素明显更多
print(1 if sum(1 for p in im.getdata() if p>180) > 6000 else 0)" 2>/dev/null)
check "窗口显示载入结果" "1" "$res"

echo "[C] 无终端启动裸二进制"
clearall
env -i HOME="$HOME" PATH=/usr/bin:/bin 可执行程序/gefuege-c </dev/null >/tmp/gefuege-itest/bare.log 2>&1
check "输出提示已转交 app" "1" "$(grep -c 'Gefüge C.app' /tmp/gefuege-itest/bare.log)"
sleep 2
check "app 已接替启动" "1" "$(/tmp/fensterid | grep -c '交互式会话')"

echo "[D] 管道输入仍走脚本模式"
clearall
out=$(printf '1+2\n:beenden\n' | 可执行程序/gefuege-c 2>&1)
check "管道输出 3" "3" "$out"
check "管道模式不弹窗" "0" "$(/tmp/fensterid | grep -c '交互式会话')"

echo "[E] 参数执行不弹窗"
clearall
out=$(可执行程序/gefuege-c 示例/nativ/fakultaet.gef 2>&1)
check "参数执行结果" "3628800" "$out"
check "参数模式不弹窗" "0" "$(/tmp/fensterid | grep -c '交互式会话')"

clearall
echo "T9: $pass bestanden, $fail fehlgeschlagen"
