# 开发资料（不属于发行运行时）

这里保留原始单一 Cargo 工作区、测试脚本、旧文档和开发状态，便于对照与复现。
发行版代码已整理到 `后端语言-Gefüge/`、`前端语言-Gestalt/`、`文档/`、`示例/`。

- `源代码/`：原始工作区（Cargo.toml、kisten、dritte、beispiele、dokumentation、werkzeuge）
- `STATUS.md`、`LIZENZ.md`：开发阶段快照
- 构建需要 Rust 1.85+ 与网络（重建依赖）；二进制已放在 `可执行程序/`

这些脚本与测试不属于语言运行时；语言本身没有宿主依赖。
