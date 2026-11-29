# 可执行程序

本目录是发行版中可直接运行的原生程序，全部为 arm64 Mach-O（macOS）。
源码见各语言目录；这里不包含脚本或宿主运行时。

| 程序 | 语言/实现 | 用途 |
| --- | --- | --- |
| `gefuege` | Gefüge / Rust | 完整后端：解释执行、静态检查、Cranelift 原生编译、SQLite、HTTP 服务 |
| `gefuege-c` | Gefüge / C11 | 纯 C 参考实现：REPL、HTTP 服务、JSON 持久化 |
| `gestalt` | Gestalt / Rust | 界面编译器 + 原生浏览器（窗口/离屏 PNG） |
| `werkstatt` | Rust 工具 | 项目创建、检查、测试、打包 |
| `gefuege-start` | Rust 工具 | 启动已打包的 Deuter 发行 |
| `Gefüge C.app` | 原生 macOS 应用 | 双击打开 C 版交互窗口 |

## 运行

```bash
./gefuege version
./gefuege ausführen ../示例/nativ/fakultaet.gef
./gefuege-c ../示例/nativ/fakultaet.gef
./gestalt abbilden ../示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege ../示例/lagerverwaltung/vertraege -o /tmp/lager.png
./werkstatt hilfe
```

双击 `Gefüge C.app` 可打开原生 C 解释器窗口；也可以把 `.gef` 拖到它上面。

## 说明

- 这些二进制是构建产物，不替代源码。
- 重新构建：见 `后端语言-Gefüge/解释器/*` 与 `前端语言-Gestalt/解释器/*`。
- `Gefüge C.app` 内部包含自己的 `gefuege-c` 与窗口层 `gefuege-gui`，可整体移动。
- 没有 Python、Node.js、浏览器、WebView 依赖。
