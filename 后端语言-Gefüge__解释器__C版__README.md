# Gefüge C11 实现

纯 C 的独立参考实现，不依赖 Rust、Python、Node.js 或任何宿主运行时。

- `quelle/`：词法、语法、求值、契约、状态机、表、JSON、HTTP、原生窗口
- `Makefile`：`make` 构建，`make install` 安装到 `可执行程序/`
- `说明书（中文）.md`：构建、REPL、HTTP 服务、持久化、双击运行
- `开发测试/`：120 项交互测试（开发用，不属于运行时）

```bash
make
make install
../../../可执行程序/gefuege-c ../../../示例/nativ/fakultaet.gef
```

只依赖 `cc`（C11）与 `make`。
