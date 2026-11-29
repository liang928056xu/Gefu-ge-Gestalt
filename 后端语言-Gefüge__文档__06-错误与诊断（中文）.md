# Gefüge 错误与诊断（中文）

## 1. 诊断格式

```text
datei.gef:12:9: fehler[code]: 德文说明
```

- `fehler`：错误；进程退出码 1（Rust 解释器）或 1/2（C 版：运行时 1、语法 2）
- `warnung[code]`：警告，不改变退出码

例子：

```text
hauptwerk.gef:12:9: fehler[satz.token]: „)“ erwartet, gefunden wurde „}“.
hauptwerk.gef:3:5: fehler[vertrag.invariante]: Die Invariante von „Ware“ ist verletzt.
```

## 2. 常见错误码

### 词法与语法

| 代码 | 含义 | 修正 |
| --- | --- | --- |
| `wort.unbekanntes_zeichen` | 出现非法字符 | 检查引号、全角符号 |
| `wort.schrift_offen` | 字符串未闭合 | 补 `“` |
| `wort.ganzzahl_bereich` | 整数超出 64 位 | 用小数或拆分 |
| `typ.dezimal_zu_genau` | 小数超过 4 位 | 四舍五入到 4 位 |
| `satz.token` / `satz.bezeichner` | 缺少符号/名字 | 看列号前后 |
| `satz.ausdruck_erwartet` | 表达式不完整 | 补操作数或括号 |
| `satz.block_offen` | 少了 `}` | 补块尾 |
| `satz.deklaration_erwartet` | 顶层写了语句 | 放进 `werk { beginn { … } }` |

### 名字与类型

| 代码 | 含义 |
| --- | --- |
| `namen.unbekannt` | 变量/过程/内置函数不存在 |
| `namen.doppelt` | 同一作用域重复声明 |
| `typ.konstante` | 给 `fest` 赋值 |
| `typ.wahrheitswert` | 条件不是 `Wahrheitswert` |
| `typ.dezimalzahl` | 需要数字却给了别的类型 |
| `struktur.unbekannt` | 结构名未声明 |
| `struktur.feld_fehlt` / `struktur.feld_unbekannt` | 构造缺字段/多字段 |
| `struktur.feld_doppelt` | 同一字段写两次 |

### 契约与状态

| 代码 | 含义 |
| --- | --- |
| `vertrag.vorbedingung` | `benötigt` 不满足 |
| `vertrag.nachbedingung` | `speichert` 不满足 |
| `vertrag.invariante` | `bedingung` / `gilt` 不满足 |
| `zustand.übergang_abgelehnt` | 转移不存在或守卫为假 |
| `zustand.direktzuweisung` | 用 `setze` 改状态值 |
| `zustand.feld_fehlt` | 状态构造缺字段 |
| `zustand.ziel_unbekannt` | 目标状态未声明 |

### 运行时

| 代码 | 含义 |
| --- | --- |
| `laufzeit.überlauf` | 整数/小数溢出 |
| `laufzeit.division_durch_null` | 除零或取余零 |
| `laufzeit.rekursionstiefe` | 递归超过 1024 |
| `laufzeit.index` | 列表索引越界 |
| `laufzeit.ergebnis_fehlt` | 声明了返回值却没 `ergebnis` |
| `laufzeit.schleife` | 循环超过 1000 万次 |

### 数据与服务

| 代码 | 含义 |
| --- | --- |
| `datenbank.fehler` | 表操作失败（主键冲突等） |
| `datenbank.konflikt` | 版本过期 |
| `berechtigung.anmeldung` | 缺 `sitzung` |
| `berechtigung.sitzung` | 令牌无效/过期 |
| `berechtigung.verweigert` | 角色不匹配 |
| `netzwerk.protokoll` | 协议版本不是 1 |
| `netzwerk.json` | 请求不是合法 JSON |
| `eingabe.ungueltig` | 参数缺失或类型错误 |
| `schnittstelle.nicht_unterstuetzt` | C 版没有该硬件/网络客户端 |

## 3. 调试步骤

1. **先看第一个错误**：后续错误常由第一个引起。
2. **看列号**：列号指向 token 起点，不是行尾。
3. **检查括号配对**：`{ }`、`( )`、`[ ]`、`„ “` 四类。
4. **检查作用域**：过程看不到外部变量，只能看参数。
5. **检查类型**：C 版不静态检查，错误会推迟到运行时。
6. **缩小复现**：把代码删到最小可复现片段。

Rust 版有静态类型检查，能在运行前发现大部分类型错误；C 版只有运行时检查。
