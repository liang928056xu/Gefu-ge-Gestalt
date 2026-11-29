# Gestalt 语法教程（中文）

Gestalt 用来写**原生界面**：窗口、页面、布局、控件、样式、事件、本地状态，
以及调用 Gefüge 服务。它不生成 HTML/CSS/JS；渲染由 Rust 直接画到窗口。

> 完整语法：[02-语法规则（中文）](02-语法规则（中文）.md)  
> 浏览器用法：[04-浏览器手册（中文）](04-浏览器手册（中文）.md)

---

## 1. 最小页面

`hallo.gest`：

```text
ansicht Start:
    titel ← „Hallo“
    größe ← 800 × 600
    hintergrund ← farbe(245; 247; 250)

    senkrecht:
        innenraum ← 40
        abstand ← 16
        schrift:
            inhalt ← „Hallo, Welt!“
            schriftgröße ← 32
            gewicht ← 700
        schrift:
            inhalt ← „Das ist eine native Gestalt-Seite.“
```

运行（不需要浏览器）：

```bash
./可执行程序/gestalt abbilden hallo.gest -o /tmp/hallo.png
open /tmp/hallo.png
```

`ansicht` 是页面；冒号后下一层缩进是它的内容。`←` 表示「把右边赋给左边」。

---

## 2. 文件与缩进

```gestalt
ansicht Seite:        ← 顶层，必须 0 缩进
    titel ← „Titel“   ← 4 空格
    senkrecht:        ← 4
        abstand ← 12  ← 8
```

- 只用空格，不能用 Tab
- 同一层的缩进必须完全一致
- 子级缩进必须比父级大
- 注释 `#`
- 字符串 `„…“` 或 `"…"`

一个 `.gest` 可以包含多个 `ansicht`（页面）和 `gestaltung`（样式）。

---

## 3. 页面属性

```text
ansicht Lager:
    titel ← „Lagerverwaltung“
    größe ← 1180 × 900
    hintergrund ← farbe(242; 245; 249)
    gestaltung ← „../gestaltung/erscheinung.gest“
```

常用：

| 属性 | 类型 | 说明 |
| --- | --- | --- |
| `titel` | Schrift | 窗口标题 |
| `größe` | Paar | 宽 × 高 |
| `hintergrund` | Farbe | 背景 |
| `gestaltung` | Schrift | 样式文件路径 |
| `thema` | Schrift | `hell` / `dunkel` |

---

## 4. 本地状态

```text
zustand sitzung :: Schrift ← „“
zustand benutzer :: Schrift ← „admin“
zustand suchwort :: Schrift ← „“
zustand zahlen :: Folge[Ganzzahl] ← [0; 0; 0; 0]
zustand preis :: Dezimalzahl ← 0,00
```

- `zustand 名字 [:: 类型] ← 初值`
- 状态是页面私有的；离开页面时销毁（历史返回会恢复）
- 读取时直接写名字

---

## 5. 布局

四种容器：

```text
senkrecht:      垂直排列
waagerecht:     水平排列
raster:         网格（`spalten` 指定列数）
ueberlagerung:  层叠（后面的在上）
```

```text
senkrecht:
    innenraum ← 24
    abstand ← 12
    waagerecht Kopf:
        abstand ← 8
        schrift:
            inhalt ← „Titel“
            breite ← 400
        taste Neu:
            inhalt ← „Neu“
            breite ← 120
```

常用布局属性：`breite`、`höhe`、`abstand`、`innenraum`、`außenraum`、`gewicht`、
`mindestbreite`、`mindesthöhe`。

---

## 6. 控件

```text
schrift:      inhalt ← „Text“
taste:        inhalt ← „OK“
eingabe:      wert ↔ benutzer
kennwort:     wert ↔ kennwort
mehrzeilig:   wert ↔ notiz
zahl:         wert ↔ menge
auswahl:      wert ↔ rolle
kaestchen:    wert ↔ aktiv
schalter:     wert ↔ an
schieber:     wert ↔ niveau
tabelle:      spalten ← […]; zeilen ← waren
liste:        …
karte:        titel ← „Karte“
diagramm:     art ← „linie“; daten ← punkte
fortschritt:  wert ← 42
trennlinie:
bild:
leerzustand:
ladeanzeige:
```

完整列表见语法规则第 3.2 节。

### 输入绑定

```text
eingabe Benutzer:
    platzhalter ← „Benutzerkennung“
    wert ↔ benutzer
```

`↔` 双向：用户输入写入 `benutzer`；代码改 `benutzer` 时控件也更新。
`←` 单向：只从状态流向控件。

---

## 7. 事件

```text
taste Anmelden:
    inhalt ← „Anmelden“
    bei drücken:
        setze fehler ← „“
        …
```

事件名：

```text
start  drücken  ändern  eingabe  absenden  fokus  verlassen
schließen  tick  netzwerkantwort  tastendruck
```

`bei start:` 在页面加载后执行一次；`bei tick:` 每秒一次（用于刷新）。

---

## 8. 动作

```text
setze suchwort ← „“
wechseln Bericht mit sitzung ← sitzung
fensterschließen
ergebnis wert
```

`wechseln` 跳到另一页；`mit` 把值写入目标页面的同名状态（目标页不需要声明参数，
直接读 `sitzung` 即可）。

---

## 9. 调用后端服务

```text
anfordern Lagerdienst.Anmelden
    mit benutzer ← benutzer
    mit kennwort ← kennwort
    empfangen → sitzung
    bei fehler → fehler
```

- 第一行只写 `服务.访问`
- `mit` 传参数，参数名必须与契约一致
- `empfangen → 名字` 把返回值写入状态
- `bei fehler → 名字` 捕获错误文本
- `danach:` 可以串下一步调用

链式示例：

```text
bei drücken:
    anfordern Lagerdienst.Anmelden
        mit benutzer ← benutzer
        mit kennwort ← kennwort
        empfangen → sitzung
        danach:
            anfordern Lagerdienst.Warenliste
                mit suchwort ← suchwort
                empfangen → waren
                bei fehler → fehler
        bei fehler → fehler
```

契约文件来自 `示例/*/vertraege/*.schnittstellen.json`。Gestalt 在编译期按契约检查
参数名、类型和返回类型。

---

## 10. 条件与循环

```text
wenn sitzung = „“:
    karte Anmeldung:
        …
sonst:
    senkrecht:
        …

wiederhole ware in waren:
    zeile:
        schrift:
            inhalt ← ware.bezeichnung
```

`sonst:` 必须与 `wenn` 同缩进。

---

## 11. 样式

`gestaltung` 定义命名样式：

```text
gestaltung Erscheinung:
    normal:
        hintergrund ← farbe(255; 255; 255)
        rundung ← 12
        rahmen ← 1 × farbe(220; 224; 230)
    bei zeigerkontakt:
        hintergrund ← farbe(248; 250; 253)
    bei fokus:
        rahmen ← 2 × farbe(37; 99; 235)
```

在控件上使用：

```text
karte Anmeldung:
    stil ← „Karte“
```

优先级：控件显式属性 > 状态样式 > 普通样式 > 主题默认。

---

## 12. 表格与图表

```text
tabelle Waren:
    spalten ← [„nummer“; „bezeichnung“; „bestand“]
    breiten ← [120; 320; 100]
    zeilen ← waren

diagramm Verlauf:
    art ← „linie“
    daten ← punkte
    kategorie ← „zeit“
    wertfeld ← „wert“
```

`spalten` 的字段名必须与 `zeilen` 元素类型的字段一致。

图表类型：`linie`、`saeule`、`balken`、`kreis`、`punkte`、`fläche`、`gantt`。

---

## 13. 页面导航与参数

```text
ansicht Lager:
    …

ansicht Bericht:
    zustand sitzung :: Schrift ← „“
    # 从 Lager 页跳转时，wechseln … mit sitzung ← sitzung 会覆盖这个初值
```

跳转：

```text
bei drücken:
    wechseln Bericht mit sitzung ← sitzung
```

浏览器自带地址栏、后退/前进/刷新、历史状态恢复。

---

## 14. 一个完整页面

```text
ansicht Zähler:
    titel ← „Zähler“
    größe ← 480 × 320
    hintergrund ← farbe(245; 247; 250)
    zustand zahl :: Ganzzahl ← 0

    senkrecht:
        innenraum ← 32
        abstand ← 16
        schrift:
            inhalt ← „Zähler“
            schriftgröße ← 26
            gewicht ← 700
        schrift:
            inhalt ← text(zahl)
            schriftgröße ← 48
        waagerecht:
            abstand ← 12
            taste Plus:
                inhalt ← „+1“
                breite ← 120
                bei drücken:
                    setze zahl ← zahl + 1
            taste Minus:
                inhalt ← „-1“
                breite ← 120
                bei drücken:
                    setze zahl ← zahl - 1
```

渲染：

```bash
./可执行程序/gestalt abbilden zaehler.gest -o /tmp/zaehler.png
```

---

## 15. 命令行

```bash
gestalt prüfen seite.gest --vertraege vertraege
gestalt übersetzen seite.gest --vertraege vertraege -o seite.gir
gestalt abbilden seite.gest --vertraege vertraege -o seite.png
gestalt öffnen seite.gest --vertraege vertraege --adresse http://127.0.0.1:7878
```

- `prüfen`：只校验
- `übersetzen`：生成 `.gir` JSON
- `abbilden`：离屏渲染 PNG（不需要显示器）
- `öffnen`：原生窗口 + 真实 HTTP

---

## 16. 常见错误

| 代码 | 原因 | 修正 |
| --- | --- | --- |
| `gestalt.einzug` | 缩进不一致 | 同级对齐，只用空格 |
| `gestalt.kopf` | 标题行写成 `ansicht X` 少冒号 | 补 `:` |
| `gestalt.unbekanntes_attribut` | 控件不支持该属性 | 查属性表 |
| `gestalt.ereignis_unbekannt` | 事件名拼错 | 用第 7 节列表 |
| `gestalt.aktion_unbekannt` | 动作名拼错 | `setze`/`anfordern`/`wechseln`/… |
| `gestalt.anfordern` | `mit` 写在同一行 | 换到下一层 |
| `vertrag.parameter` | 参数名与契约不符 | 对照 `.schnittstellen.json` |
| `gestalt.typ` | 状态类型与表达式不符 | 检查 `::` 后类型 |

---

## 17. 练习

1. 做一个登录页，两个输入框 + 一个按钮，点击后把用户名显示在标题下。
2. 用 `wenn` 切换「已登录/未登录」两种界面。
3. 用 `tabelle` 展示一个 `Folge[Ware]`，列为编号、名称、库存。
4. 用 `diagramm` 画一条温度曲线（数据来自后端）。
5. 加 `bei tick:` 每秒刷新一次数据。
6. 把练习 1 接到 Gefüge 的 `Laden` 示例，真实登录。

---

## 18. 与 Gefüge 的分工

| 放在 Gestalt | 放在 Gefüge |
| --- | --- |
| 布局、颜色、字体 | 业务规则 |
| 输入暂存与格式提示 | 最终校验 |
| 调用服务、展示结果 | 数据库与权限 |
| 页面导航 | 会话与角色 |

Gestalt 可以做前端校验，但**不能**作为安全边界；真正的权限判断在 Gefüge 服务里。
