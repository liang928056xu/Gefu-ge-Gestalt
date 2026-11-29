#!/bin/bash
# 汇总所有交互测试
HIER="$(cd "$(dirname "$0")" && pwd)"
WURZEL="$(cd "$HIER/../../../.." && pwd)"
cd "$WURZEL"
total_pass=0; total_fail=0
run() { # name script
  out=$("$2" 2>/dev/null)
  p=$(echo "$out" | tail -1 | sed -n 's/.*: \([0-9]*\) bestanden.*/\1/p')
  f=$(echo "$out" | tail -1 | sed -n 's/.*, \([0-9]*\) fehlgeschlagen.*/\1/p')
  printf "  %-46s %2s bestanden, %2s fehlgeschlagen\n" "$1" "${p:-?}" "${f:-?}"
  total_pass=$((total_pass + ${p:-0})); total_fail=$((total_fail + ${f:-0}))
  [ "${f:-1}" != "0" ] && echo "$out" | grep FAIL | sed 's/^/      /'
}
run "T1 CLI 参数执行"      "$HIER"/t1_cli.sh
run "T2 管道 REPL"         "$HIER"/t2_pipe.sh
run "T3 交互提示分支"      "$HIER"/t3_tty.sh
run "T4 多行与续行"        "$HIER"/t4_multi.sh
run "T5 错误与退出码"      "$HIER"/t5_err.sh
run "T6 服务访问命令行"    "$HIER"/t6_svc.sh
run "T8 原生窗口"          "$HIER"/t8_gui.sh
run "T9 启动方式"          "$HIER"/t9_launch.sh
run "T10 边界与异常输入"   "$HIER"/t10_probe.sh
run "T11 服务与 CLI 共用数据文件" "$HIER"/t11_shared.sh
p=$(python3 "$HIER"/t7_http.py 2>&1 | tail -1 | sed -n 's/.*: \([0-9]*\) bestanden.*/\1/p')
f=$(python3 "$HIER"/t7_http.py 2>&1 | tail -1 | sed -n 's/.*, \([0-9]*\) fehlgeschlagen.*/\1/p')
printf "  %-46s %2s bestanden, %2s fehlgeschlagen\n" "T7 HTTP 服务" "${p:-?}" "${f:-?}"
total_pass=$((total_pass + ${p:-0})); total_fail=$((total_fail + ${f:-0}))
echo "------------------------------------------------------------"
printf "  GESAMT: %d bestanden, %d fehlgeschlagen\n" "$total_pass" "$total_fail"
