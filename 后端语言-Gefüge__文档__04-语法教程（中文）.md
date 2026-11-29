# Gefüge 语法教程（中文）

这是一门**用德语书写**的后端语言。关键字、类型名、诊断信息都是德语；但语法很小，
本教程按「能写程序」的顺序讲完。读完后你应该能独立写出结构、表、状态机和服务。

> 语法参考：[02-语法规则（德文原文）](02-语法规则（德文原文）.md)  
> 标准库：[05-标准库参考（中文）](05-标准库参考（中文）.md)

---

## 1. 第一个程序

新建 `hallo.gef`：

```text
werk Begrüßung {
    beginn {
        wert name :: Schrift := „Welt“
        ausgeben „Hallo, “ + name + „!“
    }
}
```

运行：

```bash
../可执行程序/gefuege ausführen hallo.gef
# Hallo, Welt!
```

三个概念：

- `werk` 是程序入口，里面必须有 `beginn { … }`。
- `wert` 声明变量，`::` 后是类型，`:=` 后是初值。
- `ausgeben` 打印一行。

字符串用德语引号 `„…“` 或普通双引号 `"…"`，两种都行。

---

## 2. 词法规则

### 2.1 注释

```text
// 单行注释
/* 多行
   注释，不嵌套 */
```

### 2.2 标识符

以 Unicode 字母或 `_` 开头，后接字母、数字、`_`。德语变音和中文都可以：

```text
wert menge :: Ganzzahl := 3
wert 数量 :: Ganzzahl := 4
```

### 2.3 数字

- 整数：`42`、`1_000_000`（下划线可读性分隔）
- 十进制：`18,50`、`0,001`（**逗号**，不是点）
- 没有负数字面量：`-5` 是「取负」运算符
- 小数最多 4 位，超出是编译错误

```text
wert preis :: Dezimalzahl := 18,50
wert negativ :: Ganzzahl := -5
```

### 2.4 字符串与转义

```text
„Zeile 1\nZeile 2“
„Tab\there“
„Anführungszeichen: \“ “
„Unicode: \u{1F600}“
```

支持 `\n \t \r \\ \" \„ \“ \u{…}`。

### 2.5 分隔符与运算符

```text
{ } ( ) [ ] ; , . @ -> → + - * / % = <> < > <= >= := :: :
```

- 分号可写可不写；换行不是语句分隔符，所以下面两行等价：

```text
wert a :: Ganzzahl := 1; wert b :: Ganzzahl := 2
wert a :: Ganzzahl := 1
wert b :: Ganzzahl := 2
```

- 不等号是 `<>`，不是 `!=`
- 逻辑运算用单词 `und`、`oder`、`nicht`

---

## 3. 类型

### 3.1 基本类型

| 类型 | 说明 | 例子 |
| --- | --- | --- |
| `Ganzzahl` | 64 位有符号整数 | `42` |
| `Dezimalzahl` | 定点小数，4 位 | `18,50` |
| `Schrift` | UTF-8 字符串 | `„Hallo“` |
| `Wahrheitswert` | `wahr` / `falsch` | `wahr` |
| `Nichts` | 唯一值 `nichts` | `nichts` |
| `Zeitpunkt` | Unix 微秒 | `jetzt[]` |
| `Folge[T]` | 同类型列表 | `[1; 2; 3]` |
| `Paar[A, B]` | 两个位置 | 类型声明用 |
| `Vielleicht[T]` | 可能为空 | 表可空列 |

### 3.2 类型标注

```text
wert a :: Ganzzahl := 1          // 明确类型
wert b := 1                       // 由初值推断
fest PI :: Dezimalzahl := 3,1416  // 常量，不能 setze
```

**类型是强制的**：`wert a :: Ganzzahl := „x“` 在 Rust 版是编译错误；C 版在运行时
按操作检查类型。不要依赖 C 版的宽松。

### 3.3 列表

```text
wert zahlen :: Folge[Ganzzahl] := [3; 1; 2]
wert leer :: Folge[Schrift] := []
```

打印是 `[3; 1; 2]`。索引从 0 开始：

```text
ausgeben zahlen[0]     // 3
```

列表是值语义：`für` 遍历副本，函数返回新列表。没有原地 `push`，用
`anfügen[liste; wert]` 得到新列表。

### 3.4 小数精确性

```text
ausgeben 0,1 + 0,2        // 0,30
ausgeben 10,0 / 3,0       // 3,3333
ausgeben 1,5 * 2          // 3,00
```

没有 `double` 中间层；除法四舍五入到 4 位。溢出是运行时错误。

---

## 4. 表达式

### 4.1 算术

```text
1 + 2 * 3          // 7
(1 + 2) * 3        // 9
10 / 3             // 3（整数除法）
10 % 3             // 1
-5 + 2             // -3
```

混合整数/小数会自动升为小数：

```text
ausgeben 2 * 1,5   // 3,00
```

### 4.2 比较与逻辑

```text
1 = 1              // wahr
1 <> 2             // wahr
1 < 2 und 3 > 2    // wahr
nicht falsch       // wahr
```

条件必须是 `Wahrheitswert`，没有「非零即真」。`und`/`oder` 短路求值。

### 4.3 字符串

```text
„Hallo“ + „, “ + „Welt“   // Hallo, Welt
länge[„Hallo“]             // 5
groß[„abc“]                // ABC
enthält[„Hallo“; „all“]    // wahr
```

### 4.4 优先级（高 → 低）

```text
.  []       字段 / 索引
-           取负
* / %       乘除余
+ -         加减
= <> < > <= >=  比较
und         逻辑与
oder        逻辑或
```

`nicht` 绑定紧随其后的比较：`nicht a = b` 是 `nicht (a = b)`。

---

## 5. 语句与控制流

### 5.1 条件

```text
wenn bestand < mindestbestand {
    ausgeben „Nachbestellen“
} sonst wenn bestand = 0 {
    ausgeben „Leer“
} sonst {
    ausgeben „OK“
}
```

### 5.2 循环

```text
wert i :: Ganzzahl := 0
solange i < 3 {
    ausgeben i
    setze i := i + 1
}

für n in [1; 2; 3] {
    ausgeben n * 2
}
```

`solange` 有 1000 万次保护上限；`für` 遍历列表副本。

### 5.3 结果

```text
verfahren Doppelt [n :: Ganzzahl] ergibt Ganzzahl {
    ergebnis n * 2
}
```

`ergebnis` 立即返回。过程声明了结果却走到结尾，是运行时错误。

---

## 6. 过程与契约

```text
verfahren Rabatt [preis :: Dezimalzahl; menge :: Ganzzahl] ergibt Dezimalzahl {
    benötigt preis >= 0
    benötigt menge > 0
    speichert ergebnis >= 0
    wenn menge >= 10 {
        ergebnis preis * 0,9
    }
    ergebnis preis
}
```

- `benötigt`：前置条件，进入函数体前检查
- `speichert`：后置条件，返回前检查
- `gilt`：不变式，过程结束时检查
- 契约行必须写在函数体开头（同一个 `{` 内），不是单独的块

过程**看不到外部变量**，只能看到参数。所有状态通过参数和返回值传递。

递归：

```text
verfahren Fakultät [n :: Ganzzahl] ergibt Ganzzahl {
    wenn n <= 1 { ergebnis 1 }
    ergebnis n * Fakultät[n - 1]
}
```

最大深度 1024。

---

## 7. 结构

```text
gefüge Ware {
    nummer :: Schrift
    bezeichnung :: Schrift
    bestand :: Ganzzahl
    preis :: Dezimalzahl

    bedingung bestand >= 0
    bedingung preis >= 0
}
```

构造（类型名必须大写开头）：

```text
wert w :: Ware := Ware {
    nummer: „A-1“,
    bezeichnung: „Schraube“,
    bestand: 10,
    preis: 0,50
}
```

规则：

- 每个字段必须且只能出现一次
- `bedingung` 是结构不变式，构造后检查
- 字段分隔符 `,` 或 `;` 都行，末尾可多一个
- 访问：`w.bestand`
- 打印：`Ware{bestand: 10, bezeichnung: Schraube, nummer: A-1, preis: 0,50}`
  （字段按字母序）

没有可变字段赋值；要「修改」就构造一个新值。

---

## 8. 表与存储

```text
tabelle Lager {
    nummer :: Schrift @schlüssel
    bezeichnung :: Schrift
    bestand :: Ganzzahl
    preis :: Dezimalzahl
    notiz :: Schrift @optional
}
```

`@schlüssel` 主键、`@eindeutig` 唯一、`@optional` 可空。

内置操作：

```text
wert alle :: Folge[Lager] := speicher_alle[Lager]
wert treffer :: Folge[Lager] := speicher_suchen[Lager; „schraube“]

speicher_anlegen[Lager; Lager { nummer: „X-1“, bezeichnung: „Test“,
                               bestand: 5, preis: 1,20 }]

wert geändert :: Lager := Lager { … }
speicher_aktualisieren[Lager; geändert]
speicher_löschen[Lager; „X-1“]
wert v :: Ganzzahl := speicher_version[Lager; „X-1“]
```

带版本更新：

```text
wert neu :: Lager := speicher_aktualisieren_versioniert[Lager; geändert; v]
```

版本不匹配会抛 `datenbank.konflikt`，可用 `versuche` 捕获。

> **实现差异**：Rust 版把表写进 SQLite；C 版放在内存，可用 `--daten x.json`
> 保存为 JSON 文件。表名和字段语义一致。

---

## 9. 状态机

```text
zustandswerk Auftrag {
    zustand Neu {
        nummer :: Schrift
        menge :: Ganzzahl
    }
    zustand Geprüft {
        nummer :: Schrift
        menge :: Ganzzahl
    }
    zustand Freigegeben {
        nummer :: Schrift
        menge :: Ganzzahl
    }

    anfang Neu
    ende Freigegeben

    wechsel Neu -> Geprüft {
        voraussetzung prüfbar
        ausführen protokolliere
    }

    wechsel Geprüft -> Freigegeben {
        voraussetzung freigebbar
    }
}
```

守卫与动作：

```text
verfahren prüfbar [a :: Auftrag@Neu] ergibt Wahrheitswert {
    ergebnis a.menge > 0
}

verfahren protokolliere [a :: Auftrag@Neu] {
    ausgeben „geprüft: “ + a.nummer
}
```

使用：

```text
wert a :: Auftrag@Neu := Auftrag@Neu { nummer: „A-1“, menge: 5 }
überführen a nach Geprüft
ausgeben zustand_name[a]      // Geprüft
```

规则：

- 守卫返回 `wahr` 才允许转移；否则 `zustand.übergang_abgelehnt`
- 数据字段随状态转移保留
- 旧状态的值在转移后失效（不能再用旧类型）
- 状态字段在不同状态间应保持同一 schema

---

## 10. 接口、服务与 HTTP

```text
schnittstelle Lagerdienst {
    zugang Anmelden [benutzer :: Schrift; kennwort :: Schrift] ergibt Schrift
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung
    zugang WareAnlegen [nummer :: Schrift; preis :: Dezimalzahl] ergibt Ware
        @anmeldung @rolle: verwalter
}

dienst Lagerdienst {
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung {
        ergebnis speicher_suchen[Ware; suchwort]
    }
}
```

- `@anmeldung` 需要有效的 `sitzung` 令牌
- `@rolle: verwalter` 还要求会话角色匹配
- 服务启动：`gefuege dienst 文件.gef --datenbank x.db --adresse 127.0.0.1:7878`

请求：

```json
{
  "protokoll": 1,
  "schnittstelle": "Lagerdienst",
  "zugang": "Anmelden",
  "parameter": { "benutzer": "admin", "kennwort": "gefuege2026" },
  "sitzung": null
}
```

回答：

```json
{"ok": true, "daten": "…"}
{"ok": false, "fehler": {"art": "berechtigung.verweigert", "text": "…"}}
```

C 版同样支持这套协议，见
[C版说明书](../解释器/C版/说明书（中文）.md)。

---

## 11. 导入与模块

```text
importiere „module/mathe.gef“ als Mathe

werk Haupt {
    beginn {
        ausgeben Quadrat[9]
    }
}
```

- 路径相对于当前文件
- 同一文件只加载一次
- 循环导入是错误
- 目前是扁平合并，别名只是语法占位，没有真正命名空间

---

## 12. 错误处理

```text
versuche {
    wert a :: Ganzzahl := ganzzahl[„abc“]
    ausgeben a
} fange e {
    ausgeben „fehlgeschlagen: “ + e
}
```

- `wirf „文本“` 抛错
- `versuche … fange name { … }` 捕获任何错误，`name` 是错误文本
- 未捕获错误退出码 1
- 常见错误码：`laufzeit.division_durch_null`、`laufzeit.überlauf`、
  `vertrag.invariante`、`zustand.übergang_abgelehnt`、`datenbank.konflikt`

---

## 13. 标准库速查

| 类别 | 函数 |
| --- | --- |
| 文本 | `länge` `text` `groß` `klein` `enthält` `ersetzt` `teile` `teil` `verbinde` |
| 数字 | `ganzzahl` `dezimal` `abs` `runde` `aufrunden` `abrunden` `wurzel` `sinus` `kosinus` `zufall` |
| 列表 | `anfügen` `sortiert` `summe` `mittelwert` `minimum` `maximum` |
| 统计 | `median` `standardabweichung` `korrelation` `lineare_regression` |
| 时间 | `jetzt` `warte` |
| 安全 | `kennwort_hash` `kennwort_prüfen` `sitzung_*` |
| 文件 | `datei_lesen` `datei_schreiben` `datei_anfügen` `datei_existiert` `datei_löschen` `verzeichnis_anlegen` `verzeichnis_liste` `pfad_verbinden` |
| 表 | `speicher_alle` `speicher_suchen` `speicher_anlegen` `speicher_aktualisieren` `speicher_löschen` `speicher_version` `speicher_aktualisieren_versioniert` |
| 状态 | `zustand_name` `zustand_werk` |
| 网络 | `http_anfrage` |

调用一律用方括号和分号：`länge[liste]`、`teil[text; 0; 3]`。

---

## 14. 完整示例：库存

```text
tabelle Ware {
    nummer :: Schrift @schlüssel
    name :: Schrift
    bestand :: Ganzzahl
    mindestbestand :: Ganzzahl
    preis :: Dezimalzahl
}

schnittstelle Lagerdienst {
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung
    zugang Buchen [nummer :: Schrift; menge :: Ganzzahl] ergibt Ware @anmeldung
}

dienst Lagerdienst {
    zugang Warenliste [suchwort :: Schrift] ergibt Folge[Ware] @anmeldung {
        ergebnis speicher_suchen[Ware; suchwort]
    }

    zugang Buchen [nummer :: Schrift; menge :: Ganzzahl] ergibt Ware @anmeldung {
        wert treffer :: Folge[Ware] := speicher_suchen[Ware; nummer]
        wenn länge[treffer] = 0 {
            wirf „Ware nicht gefunden.“
        }
        wert w :: Ware := treffer[0]
        wert neu :: Ganzzahl := w.bestand + menge
        wenn neu < 0 {
            wirf „Bestand darf nicht negativ werden.“
        }
        ergebnis speicher_aktualisieren[Ware; Ware {
            nummer: w.nummer,
            name: w.name,
            bestand: neu,
            mindestbestand: w.mindestbestand,
            preis: w.preis
        }]
    }
}

werk Initialisieren {
    beginn {
        wenn länge[speicher_alle[Ware]] = 0 {
            speicher_anlegen[Ware; Ware {
                nummer: „A-1“,
                name: „Schraube“,
                bestand: 100,
                mindestbestand: 20,
                preis: 0,50
            }]
        }
    }
}
```

---

## 15. 常见错误

| 现象 | 原因 | 修正 |
| --- | --- | --- |
| `satz.ausdruck_erwartet` | 少了右括号/操作数 | 检查 `}`、`)`、`]` |
| `namen.unbekannt` | 变量未声明或拼错 | 先 `wert` 声明 |
| `typ.konstante` | 给 `fest` 赋值 | 用 `wert` 或不要赋值 |
| `zustand.direktzuweisung` | 用 `setze` 改状态 | 用 `überführen` |
| `struktur.feld_fehlt` | 构造少字段 | 补齐所有字段 |
| `laufzeit.rekursionstiefe` | 递归超过 1024 | 改循环或加基线 |
| `datenbank.konflikt` | 版本过期 | 重新读取最新版本 |

---

## 16. 练习

1. 写 `verfahren Mittelwert [werte :: Folge[Dezimalzahl]] ergibt Dezimalzahl`，
   空列表时用 `wirf` 报错。
2. 定义 `gefüge Konto`，带不变式「余额 >= 0」，实现存款/取款过程。
3. 定义 `zustandswerk Bestellung`：`Neu → Bezahlt → Versandt`，
   `Bezahlt` 的守卫要求金额 > 0。
4. 用 `tabelle` + `dienst` 实现一个「待办事项」服务，支持添加、列表、完成。
5. 把练习 4 接到 Gestalt 界面（见前端教程）。

---

## 17. 两种运行方式

| 场景 | Rust 版 | C 版 |
| --- | --- | --- |
| 运行程序 | `gefuege ausführen x.gef` | `gefuege-c x.gef` |
| 交互 REPL | 无 | `gefuege-c` |
| 静态类型检查 | 有 | 无（运行时检查） |
| SQLite | 有 | JSON 文件 |
| HTTP 服务 | 有 | 有 |
| Modbus/MQTT/串口 | 有 | 无 |
| 原生编译 | Cranelift | 无 |

日常开发建议用 Rust 版；需要嵌入、审计或演示「零宿主」时用 C 版。
两版共享同一份语法，示例可直接互换。
