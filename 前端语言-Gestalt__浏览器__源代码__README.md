# 浏览器源代码（渲染层）

这里是 Gestalt 浏览器中与窗口、绘制、排版、事件相关的源码快照。
完整可构建工程在 `../../解释器/Rust版/gestalt/`。

| 文件 | 作用 |
| --- | --- |
| `main.rs` | CLI：prüfen / übersetzen / öffnen / abbilden |
| `betrachter.rs` | 原生窗口、输入、焦点、滚动、页面栈 |
| `raster.rs` | tiny-skia 光栅化：矩形、圆角、路径、图像 |
| `abbildung.rs` | 离屏渲染、文字度量、PNG 输出 |
| `laufzeit.rs` | 布局、绑定求值、事件、HTTP、表格、图表 |

## 构建

```bash
cd 前端语言-Gestalt/解释器/Rust版
cargo build --release
```

依赖：Rust 1.85+、tiny-skia、fontdue、png、本地 minifb。
没有浏览器引擎、没有 WebView、没有 DOM。
