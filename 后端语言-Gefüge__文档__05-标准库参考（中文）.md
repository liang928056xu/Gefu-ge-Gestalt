# Gefüge 标准库参考（中文）

所有内置函数都用方括号调用，参数以 `;` 分隔：`teil[„Hallo“; 1; 3]`。
下表同时适用于 Rust 版和 C 版；C 版缺少的函数在末尾单独标注。

---

## 1. 文本

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `länge[text]` | `Ganzzahl` | UTF-8 字符数（不是字节数） |
| `text[wert]` | `Schrift` | 任意值的文本形式 |
| `groß[text]` | `Schrift` | 转大写 |
| `klein[text]` | `Schrift` | 转小写 |
| `enthält[text; teil]` | `Wahrheitswert` | 子串判断 |
| `ersetzt[text; alt; neu]` | `Schrift` | 全部替换 |
| `teile[text; trenner]` | `Folge[Schrift]` | 分割 |
| `teil[text; start; länge]` | `Schrift` | 按字符切片，越界自动截断 |
| `verbinde[folge; trenner]` | `Schrift` | 用分隔符连接 |

```text
länge[„Grüße“]                 // 5
teil[„Übergröße“; 1; 3]        // ber
teile[„a,b,c“; „,“]            // [a; b; c]
verbinde[[1; 2; 3]; „-“]       // 1-2-3
```

## 2. 数字

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `ganzzahl[wert]` | `Ganzzahl` | 字符串/小数转整数；字符串非法时报 `eingabe.ungueltig` |
| `dezimal[wert]` | `Dezimalzahl` | 字符串可用 `.` 或 `,` |
| `abs[zahl]` | 同类型 | 绝对值 |
| `runde[dez]` | `Ganzzahl` | 四舍五入 |
| `aufrunden[dez]` | `Ganzzahl` | 向上 |
| `abrunden[dez]` | `Ganzzahl` | 向下 |
| `wurzel[zahl]` | `Dezimalzahl` | 平方根（负数按 0） |
| `sinus[zahl]` | `Dezimalzahl` | 弧度 |
| `kosinus[zahl]` | `Dezimalzahl` | 弧度 |
| `zufall[]` | `Ganzzahl` | 非负随机 64 位 |
| `zufall[unten; oben]` | `Ganzzahl` | `unten <= x < oben` |

## 3. 列表

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `anfügen[folge; wert]` | 新 `Folge` | 返回副本，不修改原列表 |
| `sortiert[folge]` | 新 `Folge` | 按文本排序 |
| `summe[folge]` | 数字 | 空列表报错 |
| `mittelwert[folge]` | `Dezimalzahl` | 空列表报错 |
| `minimum[folge]` | 同元素类型 | 空列表报错 |
| `maximum[folge]` | 同元素类型 | 空列表报错 |

## 4. 统计

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `median[folge]` | `Dezimalzahl` | 偶数个取中间两数平均 |
| `standardabweichung[folge]` | `Dezimalzahl` | 样本标准差，至少 2 个值 |
| `korrelation[x; y]` | `Dezimalzahl` | 皮尔逊相关，`[-1, 1]` |
| `lineare_regression[x; y]` | `Folge[Dezimalzahl]` | `[斜率; 截距]` |

## 5. 时间

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `jetzt[]` | `Zeitpunkt` | 当前 Unix 微秒 |
| `warte[millisekunden]` | `Nichts` | 阻塞等待 |

## 6. 密码与会话

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `kennwort_hash[klar]` | `Schrift` | 随机盐 + SHA-256，格式 `salt$hash` |
| `kennwort_prüfen[klar; hash]` | `Wahrheitswert` | 常量时间比较 |
| `sitzung_erzeugen[benutzer; rolle]` | `Schrift` | 64 位十六进制令牌 |
| `sitzung_prüfen[token]` | `Schrift` | 返回用户名，无效时报错 |
| `sitzung_rolle[token]` | `Schrift` | 返回角色 |
| `sitzung_abmelden[token]` | `Nichts` | 使令牌失效 |

## 7. 文件与目录

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `datei_lesen[pfad]` | `Schrift` | 读整个文件 |
| `datei_schreiben[pfad; text]` | `Nichts` | 覆盖写，自动建父目录 |
| `datei_anfügen[pfad; text]` | `Nichts` | 追加 |
| `datei_existiert[pfad]` | `Wahrheitswert` | |
| `datei_löschen[pfad]` | `Wahrheitswert` | |
| `verzeichnis_anlegen[pfad]` | `Nichts` | 递归创建 |
| `verzeichnis_liste[pfad]` | `Folge[Schrift]` | 排序后的条目 |
| `pfad_verbinden[a; b]` | `Schrift` | 拼接路径 |

## 8. 表

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `speicher_alle[T]` | `Folge[T]` | 按第一列排序 |
| `speicher_suchen[T; begriff]` | `Folge[T]` | 文本列包含匹配 |
| `speicher_anlegen[T; wert]` | `T` | 主键/唯一冲突报错 |
| `speicher_aktualisieren[T; wert]` | `T` | 按主键更新 |
| `speicher_löschen[T; schlüssel]` | `Wahrheitswert` | 单主键 |
| `speicher_version[T; schlüssel]` | `Ganzzahl` | 隐藏版本号，初始 0 |
| `speicher_aktualisieren_versioniert[T; wert; erwartet]` | `T` | 版本不符报 `datenbank.konflikt` |

## 9. 状态

| 调用 | 返回 |
| --- | --- |
| `zustand_name[zustand]` | `Schrift` |
| `zustand_werk[zustand]` | `Schrift` |

## 10. 网络

| 调用 | 返回 | 说明 |
| --- | --- | --- |
| `http_anfrage[adresse; json]` | `Schrift` | POST 到 Gefüge 服务，返回 JSON 文本 |

## 11. 错误

| 调用 | 说明 |
| --- | --- |
| `konflikt[„文本“]` | 抛出 `datenbank.konflikt` |

## 12. C 版的差异

C 版**没有**以下内置函数，调用会返回 `schnittstelle.nicht_unterstuetzt`：

```text
modbus_lesen   modbus_schreiben
mqtt_veröffentlichen   mqtt_veroeffentlichen   mqtt_abonnieren
seriell_öffnen   seriell_oeffnen   seriell_lesen
seriell_schreiben   seriell_schließen   seriell_schliessen
```

C 版有、Rust 版没有的：

```text
http_anfrage_roh[adresse; text]   // 不做 JSON 预解析，直接发文本
```

C 版的 `zufall`、`jetzt`、`kennwort_hash` 语义与 Rust 版一致；
`groß`/`klein` 的 Unicode 覆盖范围较小（ASCII + 常见拉丁字母）。
