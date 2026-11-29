#!/bin/bash
# T8: 原生窗口交互
HIER="$(cd "$(dirname "$0")" && pwd)"
WURZEL="$(cd "$HIER/../../../.." && pwd)"
cd "$WURZEL"
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

HILFE=/tmp/gefuege-itest/fensterhilfe
if [ ! -x "$HILFE" ]; then
  echo "  构建窗口辅助程序 …"
  cc -std=gnu11 -O2 -framework ApplicationServices "$HIER/fensterhilfe.c" \
     -o "$HILFE" || { echo "  FEHLER: fensterhilfe.c ließ sich nicht bauen"; exit 2; }
fi

pkill -f "gefuege-gui|gefuege-c --interaktiv" 2>/dev/null
# 让前一个实例真正退出，否则 open 只会把旧窗口提到前面
for i in $(seq 1 20); do
  pgrep -f "gefuege-gui" >/dev/null || break
  sleep 0.2
done
echo "  启动：open -b de.gefuege.c-deuter"
open -b de.gefuege.c-deuter
# 等到窗口出现并且成为前台（否则按键事件会送给别的程序）
for i in $(seq 1 30); do
  WIN=$("$HILFE" find 2>/dev/null)
  [ -n "$WIN" ] && break
  sleep 0.2
done
sleep 0.6
# Aktivieren: open -b bringt die laufende App zuverlässig nach vorn.
open -b de.gefuege.c-deuter
for i in $(seq 1 20); do
  sleep 0.25
  vorn=$(lsappinfo front 2>/dev/null | tr -d '"')
  unser=$(lsappinfo info -only ASN -app "de.gefuege.c-deuter" 2>/dev/null \
          | sed -n 's/^.*=\(ASN:[^ ]*\)$/\1/p')
  [ -n "$vorn" ] && [ "$vorn" = "$unser" ] && break
done
sleep 0.6

check "窗口出现" "1" "$([ -n "$WIN" ] && echo 1 || echo 0)"
check "进程存在" "1" "$(pgrep -f 'gefuege-c --interaktiv' >/dev/null && echo 1 || echo 0)"

read -r X Y W H <<< "$("$HILFE" bounds)"
check "窗口尺寸 920x672" "1" "$([ "$W" = "920" ] && [ "$H" = "672" ] && echo 1 || echo 0)"
echo "  窗口位置 x=$X y=$Y 尺寸 ${W}x${H}"

# 输入框在窗口底部：x 居中，y = 窗口底 - 40
IX=$((X + W/2))
IY=$((Y + H - 42))
sleep 0.8
screencapture -x -l "$WIN" /tmp/gefuege-itest/gui-0.png
check "初始截图成功" "1" "$([ -s /tmp/gefuege-itest/gui-0.png ] && echo 1 || echo 0)"

# Nochmals nach vorn holen: im Gesamtlauf kann ein anderer Test das Fenster verdrängt haben.
open -b de.gefuege.c-deuter
sleep 1
"$HILFE" tippen "$IX" "$IY" '1+2'
for i in $(seq 1 25); do
  sleep 0.2
  [ -s /tmp/gefuege-itest/gui-0.png ] || break
done
"$HILFE" tippen "$IX" "$IY" ':hilfe'
for i in $(seq 1 25); do
  sleep 0.15
done
screencapture -x -l "$WIN" /tmp/gefuege-itest/gui-1.png

# 用像素判断输出区域是否出现文字（黑底白字）
python3 - <<'PY'
from PIL import Image
def weiss(pfad):
    im = Image.open(pfad).convert('L')
    return sum(1 for p in im.get_flattened_data() if p > 180)
before = weiss('/tmp/gefuege-itest/gui-0.png')
after = weiss('/tmp/gefuege-itest/gui-1.png')
print(f"  白像素 前={before} 后={after}  增量={after-before}")
PY
res=$(python3 -c "
from PIL import Image
def w(p):
    im = Image.open(p).convert('L')
    return sum(1 for x in im.get_flattened_data() if x > 180)
print(1 if w('/tmp/gefuege-itest/gui-1.png') > w('/tmp/gefuege-itest/gui-0.png') + 500 else 0)")
check "输出区域出现新文字" "1" "$res"

# 关闭窗口（点红色关闭钮），随后子进程应随窗口一起结束
"$HILFE" klick $((X+22)) $((Y+14))
sleep 2
check "关闭窗口后子进程退出" "1" "$(pgrep -f 'gefuege-c --interaktiv' >/dev/null && echo 0 || echo 1)"
check "关闭窗口后 GUI 退出" "1" "$(pgrep -f 'Gefüge C.app/Contents/MacOS/gefuege-gui' >/dev/null && echo 0 || echo 1)"
pkill -f "gefuege-gui" 2>/dev/null
echo "T8: $pass bestanden, $fail fehlgeschlagen"
