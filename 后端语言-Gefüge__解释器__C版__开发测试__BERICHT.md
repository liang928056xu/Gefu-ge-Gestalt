# Gefüge C — 交互测试报告

**被测程序：** `gefuege-c` 0.3.0（arm64 Mach-O，纯 C11）与 `Gefüge C.app`
**测试时间：** 2026-11-28 19:40–20:05（Asia/Shanghai）
**环境：** macOS 26.5 · Apple clang 17 · 无可用 PTY（沙箱 `openpty` 返回 EPERM）

```bash
cd 后端语言-Gefüge/解释器/C版/开发测试
./run_all.sh        # 全部交互测试，约 2 分钟
```

## 0. 汇总

| 组 | 交互方式 | 用例 | 结果 |
| --- | --- | --- | --- |
| T1 | 命令行参数（文件 / `--werk` / `--code` / `--stumm` / `prüfen`） | 7 | 通过 |
| T2 | 管道 REPL（脚本化会话） | 10 | 通过 |
| T3 | 交互提示分支（横幅 / 提示符 / 续行） | 6 | 通过 |
| T4 | 多行输入与续行（字符串、注释、括号、过程） | 8 | 通过 |
| T5 | 错误处理与退出码 | 13 | 通过 |
| T6 | 服务访问的命令行调用 | 8 | 通过 |
| T7 | HTTP 服务（curl / 并发 / 重启） | 19 | 通过 |
| T8 | 原生窗口（密码输入、截图、关闭） | 7 | 通过 |
| T9 | 启动方式（双击、文件关联、无终端） | 9 | 通过 |
| T10 | 边界与异常输入（编码、数字、REPL、并发写） | 25 | 通过 |
| T11 | 服务进程与命令行进程共用同一数据文件 | 8 | 通过 |
| **合计** | | **120** | **全部通过** |

## 1. T1 — 命令行参数执行

```bash
./可执行程序/gefuege-c 示例/nativ/fakultaet.gef              # 3628800
./可执行程序/gefuege-c 示例/lagerverwaltung/pruefungen/rechnung.gef  # 37,50
./可执行程序/gefuege-c 示例/lagerverwaltung/pruefungen/importe.gef   # 81
./可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef --werk Initialisieren
./可执行程序/gefuege-c --code 'werk X { beginn { ausgeben 6*7 } }'
./可执行程序/gefuege-c 示例/nativ/fakultaet.gef --stumm      # 无输出
./可执行程序/gefuege-c prüfen 示例/nativ/fakultaet.gef       # 只检查
```

7 项全部通过，包括「指定 `--werk`」「`--stumm` 静默」「`prüfen` 子命令」。

## 2. T2 — 管道 REPL

```bash
printf 'wert x := 5\nx*3\n:beenden\n' | ./gefuege-c    # 15
```

覆盖：表达式求值、变量跨行保留、会话内定义过程并调用、会话内定义结构并构造、
`:variablen`、`:laden`、`:werke`、`:werk`、`:zuruecksetzen`、`:version`。
10 项全部通过。

**发现并修复的问题：** 早期版本 `:zuruecksetzen` 只清空当前层，会话顶层变量仍在。
现在 `deuter_umgebung_zuruecksetzen` 直接换新环境。

## 3. T3 — 交互提示分支

Windows 版与终端 REPL 走不同分支：终端打印横幅与提示符，管道模式不打印。
沙箱内 `openpty()` 返回 `Operation not permitted`，无法创建真实 PTY，
因此用 `GEFUEGE_GUI=1` 触发与原生窗口完全相同的提示分支来验证：

| 用例 | 结果 |
| --- | --- |
| 横幅 `Gefüge C 0.3.0 — Gefüge 交互式解释器` | 通过 |
| 提示符 `gefüge> ` 出现两次 | 通过 |
| 结果显示在提示行 `gefüge> 5` | 通过 |
| 纯脚本模式无横幅 | 通过 |
| 续行提示 `       … ` | 通过 |
| 续行后仍可求值 | 通过 |

## 4. T4 — 多行输入与续行

| 用例 | 输入 | 期望 |
| --- | --- | --- |
| 字符串内换行 | `„ab<换行>cd“` | 输出两行 `ab` `cd` |
| 括号跨行 | `((1+2)<换行>*(3+4))` | 21 |
| 多行过程定义 | 6 行 `verfahren F …` 后 `F[5]` | 120 |
| 块注释跨行 | `/* a<换行>b */` | 注释被忽略 |
| 行注释 | `// …` | 忽略 |
| 空行 | 连续空行 | 跳过 |

8 项通过。

**发现并修复的问题：** 拼接多行输入时无条件补 `\n`，而 `getline()` 已带换行，
导致字符串里多出空行（`ab` / 空行 / `cd`）。现在只在上一行未以 `\n` 结尾时才补。

## 5. T5 — 错误处理与退出码

| 场景 | 退出码 | 诊断代码 |
| --- | --- | --- |
| 文件不存在 | 2 | `modul.nicht_gefunden` |
| 语法错误 | 2 | `satz.ausdruck_erwartet` |
| 运行时 `wirf` | 1 | `anwendung.fehler` |
| 未知子命令 | 2 | — |
| 需登录的调用未登录 | 1 | `berechtigung.anmeldung` |
| 业务校验失败 | 1 | `anwendung.fehler` |
| 参数类型错误 | 1 | `eingabe.ungueltig` |

诊断格式统一为 `datei:zeile:spalte: fehler[code]: deutscher Text`。
13 项通过。

## 6. T6 — 服务访问的命令行调用

```bash
./gefuege-c .../hauptwerk.gef --dienst Lagerdienst --zugang Warenliste \
  --argument suchwort=M6 --anmelden admin:gefuege2026
```

| 用例 | 结果 |
| --- | --- |
| 登录返回 64 位十六进制令牌 | 通过 |
| 错误密码被拒 | 通过 |
| `--anmelden` 后可访问 | 通过 |
| 未登录被拒 | 通过 |
| 缺参数报错 | 通过 |
| Decimal 参数 `3,75` 正确往返 | 通过 |
| `--daten` 写出 JSON 文件 | 通过 |
| `--daten` 读回数据 | 通过 |

8 项通过。

**发现并修复的两个问题：**

1. 命令行参数一律按字符串传给 `json_nach_wert`，`--argument bestand=1` 会报
   「Ganzzahl erwartet」。现在按声明类型在 `json_aus_text()` 里转换。
2. 未指定 `--werk` 时不会执行 `Initialisieren`，登录总是「用户或密码错误」。
   现在与 HTTP 服务一致：存在 `Initialisieren` 就静默跑一次。

## 7. T7 — HTTP 服务

用 Python 的 `urllib` 独立实现客户端（不依赖 curl 的引号处理），19 项通过：

| 用例 | 结果 |
| --- | --- |
| `GET /gesundheit`、`GET /`、未知路径提示 | 通过 |
| 登录返回令牌（admin / 普通用户） | 通过 |
| 无令牌 → `berechtigung.anmeldung` | 通过 |
| 坏令牌 → `berechtigung.sitzung` | 通过 |
| 普通用户写 → `berechtigung.verweigert` | 通过 |
| 管理员写 → `ok:true` | 通过 |
| 业务错误 `Artikelnummer` 透传 | 通过 |
| 协议版本 9 → `netzwerk.protokoll` | 通过 |
| 坏 JSON → `netzwerk.json` | 通过 |
| 未知服务 / 未知访问 | 通过 |
| 出错后服务仍正常 | 通过 |
| 15 并发全部 200 | 通过 |
| 重启后旧令牌失效、可重新登录、数据保留 | 通过 |

**发现并修复的问题（二）：** T8 在连续运行时偶发失败。原因是
`applicationDidFinishLaunching` 只设置一次焦点，窗口被再次激活后输入框
不再是第一响应者。现在监听 `windowDidBecomeKey:` 并重新聚焦输入框。

**发现并修复的问题（一）：** `deuter_rufe_zugang_json()` 开头没有清空上次的
`Laufzeitfehler`，于是「坏令牌」之后的「未知访问」会错误地报成
`berechtigung.sitzung`。现在每次调用先 `fehler_loeschen()`。
这个问题在单个请求时看不出来，只有连续请求才暴露。

## 8. T8 — 原生窗口

| 用例 | 结果 |
| --- | --- |
| 双击 `.app` 后窗口出现（`Gefüge C — 交互式会话`） | 通过 |
| 解释器子进程 `gefuege-c --interaktiv` 在运行 | 通过 |
| 窗口尺寸 920×672 | 通过 |
| 截图成功 | 通过 |
| 输入 `1+2` 后输出区出现新文字（白像素 7874 → 36837） | 通过 |
| 关闭窗口后子进程退出 | 通过 |
| 关闭窗口后 GUI 退出 | 通过 |

7 项通过。窗口输入通过 CGEvent 注入，与真实键盘路径一致。

## 9. T9 — 启动方式

| 场景 | 结果 |
| --- | --- |
| `.app` 双击 → 窗口 + 子进程 | 通过 |
| Finder 用「打开方式」打开 `.gef` → 自动 `:laden` | 通过 |
| 裸二进制无终端启动 → 自动打开 `.app` | 通过 |
| 管道输入 → 脚本模式，不弹窗 | 通过 |
| 参数执行 → 不弹窗 | 通过 |

9 项通过。

## 9b. T10 — 边界与异常输入

| 类别 | 用例 | 结果 |
| --- | --- | --- |
| 编码 | BOM 容忍、CRLF、Tab 分隔、中文标识符 | 通过 |
| 数字 | i64 上下界、溢出报错、十进制最大值、四位小数上限 | 通过 |
| 运行时 | 递归深度 1024、除零、负索引、字符串越界 | 通过 |
| 统计 | 空 Folge、单值 median、单值标准差 | 通过 |
| REPL | 空输入 EOF、纯换行、未闭合块/字符串、5000 字符行、50 层括号 | 通过 |
| 并发 | 5 个进程同时写同一个 JSON 文件，0 丢失 | 通过 |

25 项通过。

### 本轮发现并修复的两个问题

**A. 未闭合输入在 EOF 时被静默丢弃。**
`printf 'werk X { beginn {\n' | gefuege-c` 之前直接以退出码 0 结束，什么都不说。
现在打印 `eingabe.unvollstaendig` 诊断，脚本模式退出码 1，交互模式仍为 0。

**B. 多进程并发写同一个 JSON 文件会丢数据（严重）。**
5 个进程同时 `--daten` 写同一文件，实测只有 3～4 条落盘——典型的
「读-改-写」竞态：每个进程各自读入旧快照，最后写入者覆盖其他人。

修复：新增 `deuter_speicher_sperren()`，用 POSIX `fcntl(F_SETLKW)` 对
`<datei>.lock` 加排他锁，锁范围覆盖**整个**「读入 → 执行 → 写出」过程。
`flock()` 在 `_POSIX_C_SOURCE` 下不可见，改用 `fcntl` 记录锁。
现在 3 次重复测试都是 5/5 写入成功。

## 9c. T11 — 服务与命令行共用数据文件

上一版留下一个设计边界：`--daten` 的锁只在命令行路径生效，HTTP 服务用线程
互斥锁。混用时服务会把 CLI 刚写入的记录覆盖掉。**本轮已修复**。

现在的规则：服务的**每一次**请求都

```
文件锁 → 重新读入 → 执行 → 如需写入则保存 → 释放锁
```

| 用例 | 结果 |
| --- | --- |
| 服务可写 | 通过 |
| CLI 写入后文件里有该记录 | 通过 |
| 服务再写不会覆盖 CLI 记录 | 通过 |
| CLI 记录仍在 | 通过 |
| 服务能读到 CLI 记录 | 通过 |
| 服务与 CLI 交替 10 轮，双方各 10 条全部保留 | 通过 |
| 服务停止后 CLI 仍可写 | 通过 |
| 外部删改文件后服务立即可见（每次重载） | 通过（见下） |

8 项通过，连跑 3 次稳定。

### 代价

每次请求都要重新解析整个 JSON 文件，实测（1000 次读请求取平均）：

| 场景 | 耗时 |
| --- | --- |
| 不带 `--daten`（基线） | 4,53 ms/请求 |
| `--daten`，4 条数据 | 5,77 ms/请求 |
| `--daten`，304 条数据（65 KB） | 9,65 ms/请求 |

即每次多 1–5 ms。对本地业务服务可以接受；如果要支撑高频写入，需要改成
增量持久化（追加日志或 SQLite），超出当前 C 参考实现的范围。

### 顺带修好的

`deuter_speicher_laden()` 以前只覆盖文件里出现的表，表里被删掉的行会留在
内存中。现在加载前先清空所有表，外部删除因此能正确传播：

```
服务写入 DEL-1 → 从文件删除 → 服务再查 DEL-1 → [] （正确）
```

## 10. 已知限制

1. **无法在沙箱里创建 PTY。** macOS 的 `openpty()` 在本环境返回 EPERM，
   `expect` 和 `script` 都因此失败。T3 改用 `GEFUEGE_GUI=1` 覆盖同一代码分支；
   真实终端行为需要在本机终端里手动确认。
2. **T8 会现场编译辅助程序。** `开发测试/fensterhilfe.c` 用 CoreGraphics
   查找窗口、读取几何、点击和输入；`t8_gui.sh` 首次运行时把它编译到
   `/tmp/gefuege-itest/fensterhilfe`，不需要预先准备任何外部工具。
3. **T7 的 15 并发是单机压测。** 只验证不会崩溃、全部返回 200，
   不衡量吞吐量。T10、T11 的并发验证的是**不丢数据**，同样不衡量吞吐。
   `--daten` 加锁后，高并发写同一文件会串行等待，这是设计行为。
4. **GUI 测试需要辅助功能/屏幕录制权限。** 首次运行可能被系统询问。

## 11. 复现方式

```bash
cd /Users/coline/Desktop/Gefüge/后端语言-Gefüge/解释器/C版
make install          # 重新构建并部署到仓库根目录
cd 开发测试
./run_all.sh          # 全部 120 项
./t5_err.sh           # 只跑某一组
```

单个用例也可以直接运行，例如：

```bash
cd /Users/coline/Desktop/Gefüge
printf '1+2\n:beenden\n' | ./可执行程序/gefuege-c
```
