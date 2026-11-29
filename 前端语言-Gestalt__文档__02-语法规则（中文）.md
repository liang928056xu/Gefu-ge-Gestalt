# Gestalt 语法规则（中文）

**版本 0.1 · IR 2 · 校对依据：`kisten/gestalt/src/satzbau.rs`、`wort.rs`**

Gestalt 是**缩进驱动**的声明式界面语言。没有 `{ }` 块，层级由行首空格数决定。
本文件是完整、可执行的语法；教程见 [03-语法教程（中文）](03-语法教程（中文）.md)。

---

## 1. 源文件

```text
扩展名   .gest
编码     UTF-8（可带 BOM）
换行     LF 或 CRLF
注释     # 到行尾
字符串   „…“ 或 "…"
```

- 只能使用**空格**缩进；制表符是错误。
- 同一层级的缩进必须完全相同。
- 默认缩进 4 空格；一个块的首行缩进决定该块宽度。
- 顶层 `ansicht`、`gestaltung` 必须从第 1 列开始。

```text
ansicht Start:
    titel ← „Hallo“
    senkrecht:
        schrift:
            inhalt ← „Welt“
```

---

## 2. 词法

### 2.1 标识符

```ebnf
bezeichner = ( buchstabe | "_" ) , { buchstabe | ziffer | "_" } ;
```

允许 Unicode 字母与数字。`schrift`、`tabelle` 等是上下文关键字：作为控件类型时是关键字，
在 `.` 之后可以作为字段名。

### 2.2 数字

```ebnf
zahl = ziffer , { ziffer | "_" } , [ "." , ziffer , { ziffer } ] ;
```

支持 `42`、`3.14`、`1_000`。**也可用十进制逗号** `3,14`（词法器同时接受）。

### 2.3 字符串

```ebnf
schrift = "„" , { zeichen | flucht } , "“"
        | '"' , { zeichen | flucht } , '"' ;
flucht  = "\" , ( "n" | "t" | "r" | "\" | '"' | "„" | "“" | "u{" , hex , "}" ) ;
```

### 2.4 运算符

```text
←  ↔  →  ×  +  -  *  /  %  =  <>  <  >  <=  >=  ( ) [ ] . : ; ,
```

- `←` 单向绑定/赋值；`↔` 双向绑定；`→` 接收方向
- `×` 构造 `Paar`，不是乘法
- 无 `!=`；不等是 `<>`

---

## 3. 文件结构

```ebnf
datei      = { einheit } , eof ;
einheit    = ansicht | gestaltung ;
ansicht    = "ansicht" , bezeichner , ":" , { ansicht_zeile } ;
gestaltung = "gestaltung" , bezeichner , ":" , { stilregel } ;
```

`baustein`（组件）在 0.1 中**未实现**，出现会报
`gestalt.baustein_nicht_unterstuetzt`。

### 3.1 视图行

```ebnf
ansicht_zeile = eigenschaft | zustandsdekl | ereignis | knoten ;
eigenschaft   = bezeichner , ( "←" | "↔" ) , ausdruck ;
zustandsdekl  = "zustand" , bezeichner , [ "::" , typ ] , "←" , ausdruck ;
ereignis     = "bei" , ereignisname , ":" , { aktion } ;
ereignisname = "start" | "drücken" | "ändern" | "eingabe" | "absenden"
             | "fokus" | "verlassen" | "schließen" | "tick"
             | "netzwerkantwort" | "tastendruck" ;
```

### 3.2 节点（容器、控件、条件、循环）

```ebnf
knoten      = behaelter | steuerelement | bedingung | schleife ;
behaelter   = ( "senkrecht" | "waagerecht" | "raster" | "ueberlagerung" | "überlagerung" )
              , [ bezeichner ] , ":" , { knoten_zeile } ;
steuerelement = steuertyp , [ bezeichner ] , ":" , { knoten_zeile } ;
bedingung   = "wenn" , ausdruck , ":" , { knoten_zeile }
              [ "sonst" , ":" , { knoten_zeile } ] ;
schleife    = "wiederhole" , bezeichner , "in" , ausdruck , ":" , { knoten_zeile } ;

knoten_zeile = eigenschaft | ereignis | knoten ;
```

`sonst` 必须与 `wenn` 同缩进，且紧跟在 `wenn` 块之后。

#### 控件类型

```text
schrift  taste  eingabe  kennwort  mehrzeilig  zahl  auswahl
kaestchen  schalter  schieber  tabelle  liste  karte  diagramm
fortschritt  bild  trennlinie  reiter  menue  seitenleiste
statuszeile  suche  datum  zeit  datei  leerzustand  ladeanzeige
```

别名：`kontrollkaestchen` = `kaestchen`。

### 3.3 动作

```ebnf
aktion = "setze" , bezeichner , "←" , ausdruck
       | "wechseln" , bezeichner , { "mit" , bezeichner , "←" , ausdruck }
       | "fensterschließen" | "fensterschliessen"
       | "ergebnis" , ausdruck
       | anforderung ;

anforderung = "anfordern" , bezeichner , "." , bezeichner ;  (* danach eingerückter Block *)
anforderungsblock = { anforderungszeile } ;
anforderungszeile = "mit" , bezeichner , "←" , ausdruck
                  | "empfangen" , "→" , bezeichner
                  | "bei" , "fehler" , "→" , bezeichner
                  | "danach" , ":" , { aktion } ;
```

注意：`anfordern` 行**只写服务和访问名，没有冒号**；`mit`/`empfangen`/
`bei fehler`/`danach` 都在下一层缩进。这是与旧规范最大的差异。

```text
taste Anmelden:
    inhalt ← „Anmelden“
    bei drücken:
        anfordern Lagerdienst.Anmelden
            mit benutzer ← benutzer
            mit kennwort ← kennwort
            empfangen → sitzung
            bei fehler → fehler
```

### 3.4 样式

```ebnf
stilregel = ( "normal" | "bei" , zustandsname ) , ":" , { eigenschaft } ;
zustandsname = "zeigerkontakt" | "gesperrt" | "fokus" | "ausgewählt"
             | "gedrückt" | "fehler" | "warnung" | "erfolg" ;
```

```text
gestaltung Erscheinung:
    normal:
        hintergrund ← farbe(255; 255; 255)
    bei zeigerkontakt:
        hintergrund ← farbe(240; 244; 250)
```

---

## 4. 类型

```ebnf
typ = "Schrift" | "Ganzzahl" | "Dezimalzahl" | "Wahrheitswert"
    | "Nichts" | "Farbe" | "Paar"
    | "Folge" , "[" , typ , "]"
    | bezeichner ;        (* 结构/表类型，来自契约 *)
```

`Paar` 只作为类型名（无参数），`×` 产生值。`Vielleicht` 在 Gestalt 中不单独出现，
可空性由契约处理。

---

## 5. 表达式

```ebnf
ausdruck   = oder ;
oder       = und , { "oder" , und } ;
und        = gleichheit , { "und" , gleichheit } ;
gleichheit = vergleich , { ( "=" | "<>" ) , vergleich } ;
vergleich  = summe , { ( "<" | ">" | "<=" | ">=" ) , summe } ;
summe      = produkt , { ( "+" | "-" ) , produkt } ;
produkt    = paar , { ( "*" | "/" | "%" ) , paar } ;
paar       = einheit , [ "×" , einheit ] ;
einheit    = [ "-" ] , [ "nicht" ] , postfix ;
postfix    = primitiv , { "." , bezeichner | "[" , ausdruck , "]" } ;

primitiv   = zahl | schrift | "wahr" | "falsch" | "nichts"
           | "[" , [ ausdruck , { ";" , ausdruck } ] , "]"
           | "farbe" , "(" , ausdruck , ";" , ausdruck , ";" , ausdruck
             [ ";" , ausdruck ] , ")"
           | bezeichner , [ "(" , [ ausdruck , { ";" , ausdruck } ] , ")" ]
           | "(" , ausdruck , ")" ;
```

要点：

- `Name(...)` **永远**是函数调用；`Name[...]` 永远是索引。
- 列表分隔符是 `;`，调用参数也用 `;`。
- `farbe(r; g; b)` 或 `farbe(r; g; b; a)`，0–255。
- 没有位运算、没有 `?:`、没有赋值表达式。

### 优先级（高 → 低）

```text
.  []           字段、索引
-  nicht        一元
×               成对
* / %           乘除余
+ -             加减
< > <= >=       比较
= <>            相等
und             逻辑与
oder            逻辑或
```

---

## 6. 缩进与层级

```text
ansicht Lager:                 ← 0
    titel ← „Lager“            ← 4
    senkrecht:                 ← 4
        abstand ← 12           ← 8
        taste Neu:             ← 8
            inhalt ← „Neu“     ← 12
            bei drücken:       ← 12
                setze …        ← 16
```

规则：

1. 子行缩进必须大于父行。
2. 同级兄弟必须同缩进。
3. 缩进回退到某个已有层级，表示回到该父节点。
4. 顶层不得缩进。
5. 缩进步长在同一文件内应一致（建议 4）。

---

## 7. 校验阶段

```text
词法/缩进 → 语法 → 类型/属性/事件/契约校验 → IR(JSON) → 运行时
```

- 属性名必须属于该控件（未知属性报错）
- 事件必须是控件支持的
- `anfordern` 的参数、返回值、角色必须与 Gefüge 契约一致
- `tabelle` 的 `spalten`/`zeilen` 必须与行类型一致
- 网络返回值在运行时按契约校验，失败是 `vertrag.ungültige_antwort`

---

## 8. 版本与差异

| 项目 | 0.1 |
| --- | --- |
| 语言版本 | 0.1 |
| IR | 2 |
| 契约格式 | 1 |
| `baustein` 组件 | 未实现 |
| 远程页面 | 未实现 |
| IME / 剪贴板 / 无障碍 | 未实现 |
| 完整控件渲染 | 27 类已声明，部分仅占位 |
