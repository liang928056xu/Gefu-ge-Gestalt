# Gefüge C — 解释器手册（中文）

**版本：** C 解释器 0.2.0 · 语言 0.1 · 语法修订 2026-11-28  
**位置：** `kisten/gefuege-c/`  
**原则：** 全部功能由 C11 实现；不依赖 Rust、Python、Node.js、浏览器、WebView，
也没有运行期宿主脚本。可执行文件和 macOS 应用包都在本仓库内生成。

---

## 1. 这是什么

`gefuege-c` 是 Gefüge 语言的独立树遍历解释器（对应 Rust 工程里的「Deuter」）。
它有自己的 UTF-8 词法器、递归下降语法器、值模型、环境、过程调用、契约、
状态机、导入和标准库。它不调用 Rust 二进制，也不把源码交给别的语言执行。
macOS 窗口层 `fenster.c` 同样用 C 通过 Objective-C 运行时调用 AppKit；没有
Objective-C 源文件。

实现范围：

| 能力 | 状态 |
| --- | --- |
| UTF-8、德语关键字、`„…“` 字符串、十进制逗号 | 完整 |
| 结构 `gefüge`、表 `tabelle`、过程 `verfahren`、`werk` | 完整 |
| 状态机 `zustandswerk`、`überführen`、守卫/动作/进出块 | 完整 |
| 接口 `schnittstelle`、服务 `dienst` 的解析 | 完整 |
| 服务访问的直接命令行调用 | 完整（不经过 HTTP，`--anmelden u:p` 可先登录） |
| 契约 `benötigt` / `speichert` | 完整 |
| `gilt` | 完整（过程结束时求值） |
| 导入 `importiere`、相对路径、循环检测 | 完整 |
| 精确四位小数、溢出检查、除零检查 | 完整 |
| 过程递归、错误 `wirf`/`versuche` | 完整 |
| 文件、文本、列表、统计、密码哈希、会话 | 完整 |
| 表操作 `speicher_*` | 内存表，带键/唯一/版本 |
| JSON 文件持久化（`--daten`） | 完整（原子替换，跨进程） |
| HTTP/1.1 服务（`/aufruf`、`/gesundheit`、`/`） | 完整（多线程） |
| 会话与角色校验（`@anmeldung`、`@rolle`） | 完整（经 HTTP） |
| HTTP 客户端 `http_anfrage` | 完整 |
| SQLite | **不包含**（用 JSON 文件代替） |
| Modbus / MQTT / 串口 | **不包含** |
| 静态类型检查 | **不包含**（运行期动态检查） |
| NFC 标识符规范化 | **不包含**（按字节比较） |

没有 SQLite、Modbus/MQTT/串口和静态类型检查不是包装层缺失，而是本 C 参考
实现的明确边界；`dokumentation/gefuege/grammatik.md` 第 10 节逐条列出。

---

## 2. 构建

只需要 macOS 自带的 `cc`（clang）和 `make`：

```bash
cd kisten/gefuege-c
make            # 生成 kisten/gefuege-c/gefuege-c
make install    # 同时生成仓库根目录的 gefuege-c 和 Gefüge C.app
```

源码全部在 `quelle/`：

```text
gemeinsam.c   诊断、内存、UTF-8、缓冲、十进制
json.c        手写 JSON 解析器/生成器（含代理对与转义）
wert.c        值、类型、深拷贝、文本表示
wort.c        UTF-8 词法器
satz.c        AST、递归下降语法器、程序查询
deutung.c     求值器、环境、过程、契约、状态机、表、标准库、SHA-256、
              JSON↔Wert 转换、会话、持久化
netzwerk.c    HTTP/1.1 服务与客户端（POSIX-Sockets, pthread）
haupt.c       CLI、导入加载器、REPL、双击启动回退
fenster.c     macOS 原生窗口（纯 C 调用 AppKit），仅 .app 使用
```

---

## 3. 双击运行

构建后仓库根目录会有：

```text
Gefüge C.app/
gefuege-c
```

双击 **`Gefüge C.app`**。首次启动时 macOS 可能询问“gefuege-gui 想访问‘桌面’文件夹中的文件”，
请选择**允许**；否则 `:laden`、`datei_*` 等无法读取项目文件。应用打开一个原生 macOS 窗口，里面是交互式控制台：
上方黑色区域显示输出，下方输入框输入语句，按回车或点「Senden」。窗口由
`quelle/fenster.c` 用纯 C 通过 Objective-C 运行时调用 AppKit 创建；解释器本身
仍是 `gefuege-c`，由窗口通过管道启动为子进程。没有 Terminal 自动化，也没有
启动脚本。

**双击哪一个？**

| 目标 | 做法 |
| --- | --- |
| 图形交互 | 双击 `Gefüge C.app`（推荐） |
| 图形交互，打开某个文件 | 把 `.gef` 拖到 app 图标上，或右键「打开方式 → Gefüge C」 |
| 命令行 / 脚本 | 终端里运行 `./gefuege-c` |

`gefuege-c` 被直接双击（没有终端、也没有管道输入）时，会自动改用
`open -b de.gefuege.c-deuter` 打开 `.app`，所以两种双击都能进入窗口。
从终端启动、或把输入管道给它时，仍然是命令行 REPL：

```bash
cd /Users/coline/Desktop/Gefüge
./gefuege-c                       # 终端 REPL
printf '1+2\n:beenden\n' | ./gefuege-c   # 脚本模式
```

如果窗口没有出现：

1. 右键 `Gefüge C.app` →「打开」（首次绕过 Gatekeeper）；
2. 或在「系统设置 → 隐私与安全性」里允许；
3. 裸二进制若只想在终端跑，务必从「终端」启动，不要双击。

### 关于「不允许在终端中打开文稿」

如果双击后看到

> “gefuege-c”无法打开，因为不允许“Sandbox”在“终端”中打开文稿。

这是 macOS 的**自动化（Automation）权限**拦截：旧版本会调用 `open -a Terminal`
去开一个终端窗口，属于 Apple Event，会被 TCC 直接拒绝。

0.3.0 起已经**完全移除** Terminal 自动化调用。双击裸二进制时它只做一件事：
`open "Gefüge C.app"`，也就是启动一个普通应用，不触发任何权限询问。
如果你还看到这个弹窗，说明运行的是旧二进制，请重新构建：

```bash
cd kisten/gefuege-c && make install
```

如果确实想让程序在**终端**里跑，请自己打开「终端」，在里面执行路径，
而不是双击。

把 `.gef` 文件拖到 `Gefüge C.app` 图标上，或在 Finder 里用「打开方式 → Gefüge C」，
窗口会自动执行 `:laden <文件>`。

![Gefüge C 原生窗口](../../dokumentation/abbildungen/c-deuter.png)

从 Finder 打开 `.gef` 文件时，窗口自动载入该文件：

![Finder 打开 .gef](../../dokumentation/abbildungen/c-deuter-datei.png)

## 4. 命令行

```text
gefuege-c <datei.gef> [--werk Name] [--stumm]
gefuege-c prüfen <datei.gef>
gefuege-c ausführen <datei.gef>
gefuege-c testen <verzeichnis>
gefuege-c --code "…"
gefuege-c [--interaktiv]
gefuege-c dienst <datei.gef> [--adresse host:port] [--daten datei.json]
gefuege-c hilfe | version
```

### 4.0 作为 HTTP 服务运行

```bash
./gefuege-c dienst beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --adresse 127.0.0.1:7878 --daten daten/lager.json
```

- 启动时若存在名为 `Initialisieren` 的 werk，会自动执行一次（空表播种），
  并把结果写入 `--daten`。
- 每个连接一个线程；表操作由互斥锁串行化。
- 每次访问都重新读入数据文件，保留最新状态；写操作在文件锁内整表落盘
  （临时文件 + fsync + rename），崩溃不会留下半个文件，也不会覆盖其他进程的改动。
- 协议与 Rust 版一致：

```bash
curl -s http://127.0.0.1:7878/gesundheit
curl -s -X POST http://127.0.0.1:7878/aufruf \
  -H 'Content-Type: application/json' \
  -d '{"protokoll":1,"schnittstelle":"Lagerdienst","zugang":"Anmelden",
       "parameter":{"benutzer":"admin","kennwort":"gefuege2026"}}'
```

`@anmeldung` 需要 `sitzung` 字段；`@rolle: verwalter` 在会话角色不符时返回
`berechtigung.verweigert`。

### 4.1 运行一个 werk

```bash
./gefuege-c beispiele/nativ/fakultaet.gef
# 3628800
```

指定 werk：

```bash
./gefuege-c beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren
# Standardkonten angelegt.
# Beispielwaren angelegt.
```

### 4.2 语法/导入检查

```bash
./gefuege-c prüfen beispiele/lagerverwaltung/hintergrund/hauptwerk.gef
# prüfung erfolgreich: … (0 Strukturen, 2 Tabellen, 0 Prozeduren, 1 Dienste)
```

`prüfen` 只做词法、语法和导入检查；本实现没有静态类型检查。

### 4.3 直接调用服务访问

```bash
./gefuege-c beispiele/lagerverwaltung/hintergrund/hauptwerk.gef \
  --dienst Lagerdienst \
  --zugang Anmelden \
  --argument benutzer=admin \
  --argument kennwort=gefuege2026
# <Sitzungstoken>

# 需要登录的访问：先登录再调用
./gefuege-c …/hauptwerk.gef --dienst Lagerdienst --zugang Warenliste \
  --argument suchwort=M6 --anmelden admin:gefuege2026

# 需要登录且需要读写表：加上 --daten
./gefuege-c …/hauptwerk.gef --dienst Lagerdienst --zugang WareAnlegen \
  --argument nummer=Z-9 --argument bezeichnung=Test --argument bestand=1 \
  --argument mindestbestand=0 --argument preis=1,50 \
  --anmelden admin:gefuege2026 --daten daten/lager.json
```

参数先按 JSON 处理：`Ganzzahl`、`Dezimalzahl`、`Wahrheitswert`、`Schrift`、
`Nichts`、结构或数组（`{…}`、`[…]`）都可以直接写成 JSON 文本。
`--anmelden` 会在调用前执行服务里的 `Anmelden` 访问，并把令牌用于本次调用；
纯命令行路径不再校验 `@rolle`，角色检查只在 HTTP 服务里生效。
`--daten` 让同一条命令读出、修改、写回表文件。服务与命令行可以**同时**用同一个
文件：每一次访问都在文件锁保护下「重新读入 → 执行 → 写回」，不会互相覆盖。

### 4.4 直接执行片段

```bash
./gefuege-c --code 'werk X { beginn { ausgeben „Hallo, “ + „Welt!“ } }'
# Hallo, Welt!
```

---

## 5. 交互式 REPL

无参数启动：

```bash
./gefuege-c
```

界面：

```text
Gefüge C 0.2.0 — interaktive Sitzung
:hilfe zeigt die Befehle, :beenden schließt die Sitzung.

gefüge> 1 + 2
3
gefüge> wert x := 5
gefüge> x * 3
15
gefüge> verfahren Q [n :: Ganzzahl] ergibt Ganzzahl {
       …     ergebnis n * n
       … }
übernommen (0 Strukturen, 0 Tabellen, 1 Prozeduren, 0 Werke)
gefüge> Q[7]
49
```

规则：

- 花括号、方括号、圆括号或字符串未闭合时自动续行。
- 顶层的 `gefüge`、`tabelle`、`verfahren`、`werk`、`zustandswerk`、
  `schnittstelle`、`dienst` 会并入当前会话程序。
- 单独的表达式会求值并打印。
- 其他输入作为语句执行，变量跨输入保留。
- `:werk Name` 执行已定义的 werk；执行时环境重置。

命令：

```text
:hilfe                 命令帮助
:laden <datei.gef>     载入一个项目，替换当前程序
:werk <name>           执行 werk
:werke                 列出 werk
:variablen             列出当前作用域变量
:zuruecksetzen         清空环境
:version               版本
:beenden               退出
```

---

## 6. 语言快速示例

### 6.1 小数与精确计算

```text
werk Rechnung {
    beginn {
        wert menge :: Ganzzahl := 6
        wert preis :: Dezimalzahl := 6,25
        ausgeben menge * preis          // 37,50
        ausgeben 10,0 / 3,0             // 3,3333
    }
}
```

### 6.2 结构、不变量、过程、契约

```text
gefüge Ware {
    nummer :: Schrift
    bestand :: Ganzzahl
    bedingung bestand >= 0
}

verfahren Verkaufen [w :: Ware; n :: Ganzzahl] ergibt Ware {
    benötigt n > 0
    benötigt w.bestand >= n
    speichert w.bestand = w.bestand
    ergebnis Ware { nummer: w.nummer, bestand: w.bestand - n }
}
```

### 6.3 状态机

```text
zustandswerk Auftrag {
    zustand Neu { nummer :: Schrift }
    zustand Geprüft { nummer :: Schrift }
    anfang Neu
    ende Geprüft
    wechsel Neu -> Geprüft {
        voraussetzung prüfbar
    }
}

verfahren prüfbar [a :: Auftrag@Neu] ergibt Wahrheitswert {
    ergebnis a.nummer <> „“
}

werk Haupt {
    beginn {
        wert a :: Auftrag@Neu := Auftrag@Neu { nummer: „A-1“ }
        überführen a nach Geprüft
        ausgeben zustand_name[a]      // Geprüft
    }
}
```

### 6.4 表（进程内）

```text
tabelle Lager {
    nummer :: Schrift @schlüssel
    name :: Schrift
    menge :: Ganzzahl
}

werk Haupt {
    beginn {
        speicher_anlegen[Lager; Lager {
            nummer: „X1“, name: „Schraube“, menge: 4
        }]
        ausgeben speicher_alle[Lager]
        ausgeben speicher_version[Lager; „X1“]
    }
}
```

`speicher_aktualisieren_versioniert` 会检查隐藏版本号；版本不匹配时抛出
`datenbank.konflikt`，可用 `versuche … fange e { … }` 捕获。

---

## 7. 与 Rust 版的功能差异

详见 [Grammatik](../../dokumentation/gefuege/grammatik.md) 第 10 节。要点：

1. 不做 NFC 规范化；
2. 没有静态类型检查；
3. 没有 SQLite，用 `--daten` 的 JSON 快照代替；
4. 没有 Modbus/MQTT/串口；HTTP 服务与客户端已实现；
5. 直接命令行调用不校验 `@rolle`，HTTP 服务校验；`--anmelden` 提供令牌；
6. `gilt` 现在会在过程结束时求值；
7. `alt`、`leiht`、`teilt` 无运行期语义；
8. Unicode 大小写只覆盖 ASCII 和常见拉丁字母；
9. 运行期值不逐个释放，极长循环/会话会持续占用内存；
10. 会话令牌只存在进程内（8 小时），没有签名、没有 TLS；
11. 表持久化是整表 JSON 快照，不支持多表事务与增量 SQL。

这些差异都写进了语法说明，避免把 C 参考实现误当成完整 Rust 实现。

---

## 8. 已验证用例

```bash
cd /Users/coline/Desktop/Gefüge
./gefuege-c beispiele/nativ/fakultaet.gef                  # 3628800
./gefuege-c beispiele/lagerverwaltung/pruefungen/rechnung.gef  # 37,50
./gefuege-c beispiele/lagerverwaltung/pruefungen/importe.gef   # 81
./gefuege-c beispiele/lagerverwaltung/pruefungen/dateien.gef
./gefuege-c beispiele/lagerverwaltung/pruefungen/zustand.gef
./gefuege-c beispiele/lagerverwaltung/hintergrund/hauptwerk.gef --werk Initialisieren
```

`make test` 会依次运行仓库自带的四个语言测试。

---

## 9. 交互测试

仓库内附一套交互测试，覆盖全部运行方式：

```bash
cd kisten/gefuege-c/pruefungen
./run_all.sh        # 120 项，约 2 分钟
```

| 组 | 方式 | 用例数 |
| --- | --- | --- |
| T1 | 命令行参数执行 | 7 |
| T2 | 管道 REPL | 10 |
| T3 | 交互提示与续行 | 6 |
| T4 | 多行输入 | 8 |
| T5 | 错误与退出码 | 13 |
| T6 | 服务访问命令行 | 8 |
| T7 | HTTP 服务（含并发与重启） | 19 |
| T8 | 原生窗口 | 7 |
| T9 | 双击 / 文件关联 / 无终端启动 | 9 |
| T10 | 边界与异常输入（编码、数字、并发写） | 25 |
| T11 | 服务与命令行共用数据文件 | 8 |

结果与发现的问题见 [pruefungen/BERICHT.md](pruefungen/BERICHT.md)。

## 10. 延伸阅读

- [交互测试报告](pruefungen/BERICHT.md)
- [Gefüge 语法（完整、校对版）](../../dokumentation/gefuege/grammatik.md)
- [Gefüge 语言规范](../../dokumentation/gefuege/sprachspezifikation.md)
- [Rust 版用户手册](../../dokumentation/gefuege/benutzerhandbuch.md)
