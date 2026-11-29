# Gestalt（前端语言）

Gestalt 是一门**缩进驱动、声明式**的原生界面语言：写页面、布局、控件、样式、事件、
本地状态和 Gefüge 服务调用。它**不生成 HTML/CSS/JavaScript**，也不使用浏览器、
WebView、DOM 或 Electron；界面由 Rust 直接绘制到原生窗口。

源码扩展名 `.gest`，编译为版本化 JSON IR（`.gir`，IR 2）。

## 目录

```text
前端语言-Gestalt/
├── README.md
├── 文档/
│   ├── 01-语言规范（德文原文）.md
│   ├── 02-语法规则（中文）.md     完整 EBNF、缩进、优先级
│   ├── 03-语法教程（中文）.md     从零到完整页面
│   ├── 04-浏览器手册（中文）.md
│   └── 05-用户手册（德文原文）.md
├── 解释器/Rust版/                 lexer、parser、校验、IR、布局
├── 浏览器/
│   ├── 可执行程序/gestalt         原生窗口渲染器
│   └── 源代码/                    betrachter、raster、abbildung、laufzeit
└── 示例/                          界面源码与契约
```

## 最小示例

```text
ansicht Start:
    titel ← „Hallo“
    größe ← 640 × 400
    hintergrund ← farbe(245; 247; 250)

    senkrecht:
        innenraum ← 32
        schrift:
            inhalt ← „Hallo, Welt!“
            schriftgröße ← 28
```

```bash
../可执行程序/gestalt abbilden hallo.gest -o /tmp/hallo.png
open /tmp/hallo.png
```

## 命令行

```bash
gestalt prüfen    seite.gest --vertraege vertraege
gestalt übersetzen seite.gest --vertraege vertraege -o seite.gir
gestalt abbilden  seite.gest --vertraege vertraege -o seite.png
gestalt öffnen    seite.gest --vertraege vertraege --adresse http://127.0.0.1:7878
```

- `prüfen`：语法、属性、事件、契约校验
- `übersetzen`：生成 `.gir`
- `abbilden`：离屏渲染 PNG（不需要显示器）
- `öffnen`：原生窗口，服务调真实 HTTP

## 浏览器

「浏览器」是 Gestalt 自带的原生窗口层：

- 窗口与输入：`betrachter.rs`（minifb）
- 光栅与图形：`raster.rs`（tiny-skia）
- 排版与 PNG：`abbildung.rs`
- 事件循环与请求：`laufzeit.rs`

没有 Chromium、WebKit、DOM、CSS 引擎。界面元素是自绘的矩形、文字、路径和图像。

详见 [04-浏览器手册（中文）](文档/04-浏览器手册（中文）.md)。

## 构建

```bash
cd 解释器/Rust版
cargo build --release
```

需要 Rust 1.85+（Edition 2024）。本地 `minifb` 已随源码提供，无需联网下载窗口库。

## 文档

| 文件 | 内容 |
| --- | --- |
| [01-语言规范（德文原文）](文档/01-语言规范（德文原文）.md) | 语义、布局模型、安全边界 |
| [02-语法规则（中文）](文档/02-语法规则（中文）.md) | 完整 EBNF、缩进、优先级 |
| [03-语法教程（中文）](文档/03-语法教程（中文）.md) | 教学教程 |
| [05-用户手册（德文原文）](文档/05-用户手册（德文原文）.md) | Rust 版 CLI 与示例 |
| [04-浏览器手册（中文）](文档/04-浏览器手册（中文）.md) | 窗口、渲染、PNG、排错 |

## 与 Gefüge 的契约

Gestalt 不访问数据库。所有业务调用都走 `anfordern 服务.访问`，参数和返回类型由
`vertraege/*.schnittstellen.json` 约束。真正的权限和校验在 Gefüge 服务端。
