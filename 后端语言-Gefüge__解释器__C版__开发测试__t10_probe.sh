#!/bin/bash
# T10: 边界与异常输入
HIER="$(cd "$(dirname "$0")" && pwd)"
WURZEL="$(cd "$HIER/../../../.." && pwd)"
cd "$WURZEL"
B=可执行程序/gefuege-c
pass=0; fail=0
check() { if [ "$2" = "$3" ]; then echo "  PASS  $1"; pass=$((pass+1));
  else echo "  FAIL  $1  (erwartet: [$2], erhalten: [$3])"; fail=$((fail+1)); fi; }

# --- 输入编码 ---
printf '\xef\xbb\xbfwerk X { beginn { ausgeben 1 } }' > /tmp/gefuege-itest/bom.gef
check "BOM 容忍" "1" "$(可执行程序/gefuege-c /tmp/gefuege-itest/bom.gef 2>&1)"
printf 'werk X {\r\n beginn {\r\n  ausgeben 2\r\n }\r\n}\r\n' > /tmp/gefuege-itest/crlf.gef
check "CRLF 行尾" "2" "$(可执行程序/gefuege-c /tmp/gefuege-itest/crlf.gef 2>&1)"
printf 'werk\tX { beginn { ausgeben 3 } }' > /tmp/gefuege-itest/tab.gef
check "Tab 分隔" "3" "$(可执行程序/gefuege-c /tmp/gefuege-itest/tab.gef 2>&1)"
check "中文标识符" "14" "$(可执行程序/gefuege-c --code 'werk 计算 { beginn { wert 数量 :: Ganzzahl := 7; ausgeben 数量 * 2 } }' 2>&1)"

# --- 数字边界 ---
check "i64 上界" "9223372036854775807" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 9223372036854775807 } }' 2>&1)"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 9223372036854775808 } }' 2>&1)
echo "$out" | grep -q "wort.ganzzahl_bereich" && check "i64 溢出报错" "1" "1" || check "i64 溢出报错" "1" "0"
check "i64 下界（经减法）" "-9223372036854775808" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben -9223372036854775807 - 1 } }' 2>&1)"
check "十进制最大值" "92233720368547758,07" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 92233720368547758,07 } }' 2>&1)"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 1,23456 } }' 2>&1)
echo "$out" | grep -q "typ.dezimal_zu_genau" && check "超四位小数报错" "1" "1" || check "超四位小数报错" "1" "0"

# --- 运行时错误 ---
out=$(可执行程序/gefuege-c --code 'verfahren F [n :: Ganzzahl] ergibt Ganzzahl { ergebnis F[n+1] } werk X { beginn { ausgeben F[0] } }' 2>&1)
echo "$out" | grep -q "laufzeit.rekursionstiefe" && check "递归深度上限" "1" "1" || check "递归深度上限" "1" "0"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 1 / 0 } }' 2>&1)
echo "$out" | grep -q "laufzeit.division_durch_null" && check "除零" "1" "1" || check "除零" "1" "0"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben [10;20][-1] } }' 2>&1)
echo "$out" | grep -q "laufzeit.index" && check "负索引被拒" "1" "1" || check "负索引被拒" "1" "0"
check "字符串负索引取首字符" "a" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben „abc“[-1] } }' 2>&1)"
check "字符串越界为空" "0" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben länge[„abc“[9]] } }' 2>&1)"

# --- 统计边界 ---
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben summe[[]] } }' 2>&1)
echo "$out" | grep -q "eingabe.ungueltig" && check "空 Folge 统计报错" "1" "1" || check "空 Folge 统计报错" "1" "0"
check "median 单值" "5" "$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben median[[5]] } }' 2>&1)"
out=$(可执行程序/gefuege-c --code 'werk X { beginn { ausgeben standardabweichung[[5]] } }' 2>&1)
echo "$out" | grep -q "statistik.fehler" && check "标准差单值报错" "1" "1" || check "标准差单值报错" "1" "0"

# --- REPL 输入边界 ---
check "空输入 EOF 退出 0" "0" "$(printf '' | 可执行程序/gefuege-c >/dev/null 2>&1; echo $?)"
check "仅换行跳过" "3" "$(printf '\n\n1+2\n:beenden\n' | 可执行程序/gefuege-c 2>&1 | tail -1)"
out=$(printf 'werk X { beginn {\n' | 可执行程序/gefuege-c 2>&1)
echo "$out" | grep -q "eingabe.unvollstaendig" && check "未闭合块被报告" "1" "1" || check "未闭合块被报告" "1" "0"
check "未闭合块退出码" "1" "$(printf 'werk X { beginn {\n' | 可执行程序/gefuege-c >/dev/null 2>&1; echo $?)"
check "未闭合字符串退出码" "1" "$(printf '„offen\n' | 可执行程序/gefuege-c >/dev/null 2>&1; echo $?)"
check "超长行（5000 字符）" "5001" "$(python3 -c "print('ausgeben „' + 'x'*5000 + '“')" | 可执行程序/gefuege-c 2>&1 | wc -c | tr -d ' ')"
check "深层括号（50 层）" "1" "$(python3 -c "print('ausgeben ' + '('*50 + '1' + ')'*50)" | 可执行程序/gefuege-c 2>&1 | tail -1)"

# --- 并发写同一 JSON 文件 ---
H=示例/lagerverwaltung/hintergrund/hauptwerk.gef
rm -f /tmp/gefuege-itest/race.json /tmp/gefuege-itest/race.json.lock
可执行程序/gefuege-c $H --werk Initialisieren --daten /tmp/gefuege-itest/race.json >/dev/null 2>&1
for i in 1 2 3 4 5; do
  可执行程序/gefuege-c $H --dienst Lagerdienst --zugang WareAnlegen \
    --argument nummer="P-$i" --argument bezeichnung="T$i" --argument bestand=$i \
    --argument mindestbestand=0 --argument preis=1,0 \
    --anmelden admin:gefuege2026 --daten /tmp/gefuege-itest/race.json >/dev/null 2>&1 &
done
wait
n=$(python3 -c "
import json
d=json.load(open('/tmp/gefuege-itest/race.json'))
print(sum(1 for x in d['Ware'] if x['_daten']['nummer'].startswith('P-')))")
check "5 个并发进程无丢失" "5" "$n"

echo "T10: $pass bestanden, $fail fehlgeschlagen"
