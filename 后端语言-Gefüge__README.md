# Gefüge（后端语言）

Gefüge 是一门**德语书写、静态类型、可原生编译**的后端语言，用来写业务逻辑、
数据模型、状态机、SQLite 访问和 HTTP 服务。源码扩展名 `.gef`。

本发行版包含两个**互相独立**的实现：

| 实现 | 位置 | 特点 |
| --- | --- | --- |
| Rust 版 | `解释器/Rust版/` | 完整功能：静态类型检查、Cranelift 原生编译、SQLite、HTTP 服务、Modbus/MQTT/串口 |
| C11 版 | `解释器/C版/` | 纯 C 参考实现：词法/语法/求值/契约/状态机/JSON 持久化/HTTP 服务/原生窗口；不含静态类型检查与 SQLite |

两者共享同一份语言定义。Rust 版是完整实现，C 版用于展示「零宿主依赖」的实现方式，
并作为可嵌入的轻量运行时。

## 快速开始

```bash
# 释放版二进制
../可执行程序/gefuege ausführen 示例/nativ/fakultaet.gef

# C 版
../可执行程序/gefuege-c 示例/nativ/fakultaet.gef
```

第一个程序 `hallo.gef`：

```text
werk Begrüßung {
    beginn {
        wert name :: Schrift := „Welt“
        ausgeben „Hallo, “ + name + „!“
    }
}
```

```bash
../可执行程序/gefuege ausführen hallo.gef
# Hallo, Welt!
```

## 语言特征

- 德语关键字：`werk`、`verfahren`、`gefüge`、`zustandswerk`、`dienst` …
- 精确十进制：`18,50` 固定四位小数，无二进制浮点
- 名义类型：结构、表、状态价值不可互换
- 契约：`benötigt`（前置）、`speichert`（后置）、`gilt`（不变式）
- 状态机：`zustandswerk`、`überführen`、守卫/动作
- 表与 SQLite：`tabelle` 自动建表，`speicher_*` 参数化操作
- 服务：`schnittstelle` + `dienst`，HTTP `POST /aufruf`
- 原生编译：整数子集 → Cranelift → Mach-O/ELF/PE

## 文档

| 文件 | 内容 |
| --- | --- |
| [01-语言规范（德文原文）](文档/01-语言规范（德文原文）.md) | 规范性语义：类型、状态、契约、模块、版本 |
| [02-语法规则（德文原文）](文档/02-语法规则（德文原文）.md) | 完整 EBNF、优先级、歧义消解 |
| [03-用户手册（德文原文）](文档/03-用户手册（德文原文）.md) | Rust 版命令行与示例 |
| [04-语法教程（中文）](文档/04-语法教程（中文）.md) | 从零开始的逐步教程（**先读这个**） |
| [05-标准库参考（中文）](文档/05-标准库参考（中文）.md) | 所有内置函数的签名、语义与示例 |
| [06-错误与诊断（中文）](文档/06-错误与诊断（中文）.md) | 错误码、诊断格式、排错方法 |
| [C版说明书](解释器/C版/说明书（中文）.md) | 纯 C 解释器、REPL、HTTP 服务、持久化 |

## 目录

```text
后端语言-Gefüge/
├── 文档/
├── 解释器/
│   ├── Rust版/
│   │   ├── gefuege/          编译器、解释器、SQLite、HTTP、原生代码
│   │   ├── gemeinsam/        线协议与契约结构
│   │   └── Cargo.toml
│   └── C版/
│       ├── quelle/           全部 C11 源码
│       ├── Makefile
│       ├── gefuege-c         可执行程序
│       └── prüfungen/        120 项交互测试
└── 示例/
```

## 构建

```bash
cd 解释器/Rust版
cargo build --release
./target/release/gefuege version

cd ../C版
make install        # 输出到 ../../../可执行程序/
```

Rust 需要 1.85+（Edition 2024）、C 链接器与 SQLite（`rusqlite` 已捆绑）。
C 版只需要 `cc` 与 `make`。

## 与前端语言的关系

Gestalt 只负责界面，不直接访问数据库。它通过 `dienst` 的 JSON 契约调用 Gefüge：

```text
Gestalt:  anfordern Lagerdienst.Anmelden mit benutzer ← „admin“ …
Gefüge:   zugang Anmelden [benutzer :: Schrift; kennwort :: Schrift] ergibt Schrift { … }
```

契约文件由 `gefuege vertrag` 生成，格式见 `示例/*/vertraege/*.schnittstellen.json`。
