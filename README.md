# Gefüge · Gestalt — 开源发行版

两门独立设计、共享一套类型契约的德语编程语言：

| 语言 | 定位 | 实现 | 可执行程序 |
| --- | --- | --- | --- |
| **Gefüge**（后端语言） | 业务逻辑、数据模型、状态机、SQLite、HTTP 服务、原生编译 | Rust + C11 两个独立实现 | `可执行程序/gefuege`、`可执行程序/gefuege-c` |
| **Gestalt**（前端语言） | 原生界面、布局、事件、服务调用、界面状态 | Rust | `可执行程序/gestalt` |

> **没有宿主。** 两门语言的词法、语法、求值、类型检查、渲染、HTTP 服务全部由
> Rust 或 C 直接实现。运行时不依赖 Python、Node.js、浏览器、WebView、Electron、
> DOM 或任何宿主脚本。Gestalt 的「浏览器」是自绘窗口，不是网页浏览器。
>
> 仓库中的 `开发资料/`、`**/开发测试/` 只用于构建与验证，不属于语言运行时；
> 发行二进制本身只链接系统 C 库 / 原生框架。

## 目录

```text
.
├── 可执行程序/                 所有可直接运行的二进制
├── 后端语言-Gefüge/
│   ├── README.md               语言导览
│   ├── 文档/                   规范、语法规则、教程、标准库
│   ├── 解释器/
│   │   ├── Rust版/             完整可构建的 Rust 工作区 + 源码
│   │   └── C版/                完整可构建的 C11 解释器 + 源码
│   └── 示例/                   后端示例工程
├── 前端语言-Gestalt/
│   ├── README.md
│   ├── 文档/                   规范、语法规则、教程、浏览器手册
│   ├── 解释器/Rust版/          编译/检查/IR 源码
│   ├── 浏览器/
│   │   ├── 可执行程序/gestalt
│   │   └── 源代码/             窗口、光栅、布局、事件循环
│   └── 示例/                   界面示例
├── 示例/                       两门语言共用的完整应用
├── 文档/                       总体架构、测试矩阵、开发状态、图片
├── 开发资料/                   可构建的原始工作区与测试脚本（开发用）
└── 许可证.md
```

## 立即运行

```bash
# 后端：Rust 解释器
./可执行程序/gefuege ausführen 示例/nativ/fakultaet.gef
# 后端：C 解释器（双击运行请打开 Gefüge C.app）
./可执行程序/gefuege-c 示例/nativ/fakultaet.gef
# 前端：把界面渲染成 PNG，不需要浏览器
./可执行程序/gestalt abbilden 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege -o /tmp/lager.png
# 前端：打开原生窗口（需要本地 HTTP 服务）
./可执行程序/gestalt öffnen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege \
  --adresse http://127.0.0.1:7878
```

完整应用演示：

```bash
./可执行程序/gefuege ausführen 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank /tmp/lager.db
./可执行程序/gefuege dienst 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --datenbank /tmp/lager.db --adresse 127.0.0.1:7878 &
./可执行程序/gestalt öffnen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege \
  --adresse http://127.0.0.1:7878
```

登录账号：`admin` / `gefuege2026`（管理员），`lager` / `lager2026`（普通用户）。

## 学习路径

1. 读 [`后端语言-Gefüge/文档/04-语法教程（中文）.md`](后端语言-Gefüge/文档/04-语法教程（中文）.md)
   —— 从第一个程序到状态机、表、服务。
2. 读 [`前端语言-Gestalt/文档/03-语法教程（中文）.md`](前端语言-Gestalt/文档/03-语法教程（中文）.md)
   —— 从一页界面到事件、绑定、服务调用。
3. 查 [`后端语言-Gefüge/文档/02-语法规则（德文原文）.md`](后端语言-Gefüge/文档/02-语法规则（德文原文）.md)
   与 [`前端语言-Gestalt/文档/02-语法规则（中文）.md`](前端语言-Gestalt/文档/02-语法规则（中文）.md)
   —— 完整 EBNF 与优先级。
4. 跑 `示例/` 里的五个应用，再改它们。

## 构建

```bash
# 后端 Rust
cd 后端语言-Gefüge/解释器/Rust版 && cargo build --release

# 前端 Rust
cd 前端语言-Gestalt/解释器/Rust版 && cargo build --release

# C 版
cd 后端语言-Gefüge/解释器/C版 && make install
```

`开发资料/` 保留原始单一工作区、测试脚本和完整构建产物；它不是语言运行时的一部分。

## 版本与许可

- 语言版本：0.1
- 协议：1
- 许可：EUPL-1.2（见 [`许可证.md`](许可证.md)）；本地 minifb 保留 MIT/Apache-2.0。

详细能力与已知缺口见 [`文档/开发状态.md`](文档/开发状态.md)。
