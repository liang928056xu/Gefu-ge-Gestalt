# Gestalt 浏览器手册（中文）

这里的「浏览器」不是网页浏览器，而是 Gestalt 自带的**原生窗口渲染器**：
读取 `.gest` 或 `.gir`，完成布局、绘制、事件、服务调用和页面导航。

## 1. 它不是什么

- 不是 Chromium / WebKit / Safari / Chrome
- 不解析 HTML、CSS、JavaScript
- 没有 DOM、没有 `webview`、没有 Electron
- 不依赖网络字体、CDN 或远程页面

窗口、文字、图形、滚动、焦点全部由 Rust 直接绘制。

## 2. 组成

| 文件 | 职责 |
| --- | --- |
| `betrachter.rs` | 窗口创建、输入、鼠标、滚动、页面栈、地址栏 |
| `raster.rs` | tiny-skia 光栅：矩形、圆角、路径、图像 |
| `abbildung.rs` | 离屏渲染、文字排版、PNG 输出 |
| `laufzeit.rs` | 布局、绑定求值、事件、HTTP 调用、表格/图表 |
| `main.rs` | CLI：`prüfen`、`übersetzen`、`öffnen`、`abbilden` |

可执行程序：`浏览器/可执行程序/gestalt`。完整可构建源码在
`解释器/Rust版/gestalt/`；本目录的 `源代码/` 是渲染相关的快照，方便单独阅读。

## 3. 四种运行方式

### 3.1 校验

```bash
gestalt prüfen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege
```

检查语法、缩进、属性签名、事件能力、契约参数与返回类型。成功输出类似：

```text
prüfung erfolgreich: … (1 Ansichten, 1 Gestaltungen)
```

### 3.2 编译为 IR

```bash
gestalt übersetzen seite.gest --vertraege vertraege -o seite.gir
```

`.gir` 是版本化 JSON，包含页面树、样式、布局参数和契约引用。可以再次 `öffnen`
或 `abbilden`，不需要重新解析 `.gest`。

### 3.3 离屏渲染 PNG

```bash
gestalt abbilden seite.gest --vertraege vertraege \
  -o /tmp/seite.png --struktur /tmp/seite.json
```

- `--struktur` 额外输出控件命中区域 JSON，便于自动化测试
- 不需要显示器、不需要窗口服务器
- 常用于截图、文档和回归对比

### 3.4 原生窗口

```bash
gestalt öffnen seite.gest \
  --vertraege vertraege \
  --adresse http://127.0.0.1:7878
```

- `--adresse` 是 Gefüge HTTP 服务地址
- 页面的 `anfordern` 会真实发请求
- 窗口内可用地址栏、后退/前进/刷新
- `bei tick:` 每秒触发一次

## 4. 页面与导航

- 一个 `.gest` 可以有多个 `ansicht`
- `wechseln Ziel mit 参数 ← 值` 跳转
- 浏览器维护历史栈，返回时恢复页面状态
- 离开页面时取消定时器和未完成请求，迟到响应丢弃

## 5. 布局与绘制

| 容器 | 行为 |
| --- | --- |
| `senkrecht` | 垂直分配高度，宽度继承 |
| `waagerecht` | 水平分配宽度，`gewicht` 决定比例 |
| `raster` | 按 `spalten` 等宽网格 |
| `ueberlagerung` | 层叠，后声明在上 |

绘制顺序：背景 → 圆角/边框 → 内容 → 子控件 → 焦点/悬停覆盖。
文字使用 `fontdue` 度量与栅格化，缺字时回退字体链。

## 6. 交互

- 鼠标点击、悬停、滚轮
- 键盘输入、Backspace、Enter、方向键、Tab 焦点
- 输入框、密码框、多行文本、复选框、开关、滑杆、下拉选择
- 表格：滚动、点表头排序
- 按钮、卡片、图表

事件在 UI 线程执行；HTTP 请求在后台线程，完成后回主线程更新状态。

## 7. 服务调用

```text
anfordern Lagerdienst.Anmelden
    mit benutzer ← benutzer
    mit kennwort ← kennwort
    empfangen → sitzung
    bei fehler → fehler
```

- 参数名必须在契约里存在
- 返回值按契约校验；不匹配报 `vertrag.ungültige_antwort`
- 错误文本写入 `bei fehler →` 指定的状态
- 需要 `@anmeldung` 的访问必须带 `sitzung`

## 8. 主题与样式

- `gestaltung` 声明命名样式
- 状态：`normal`、`bei zeigerkontakt`、`bei gesperrt`、`bei fokus`、`bei gedrückt` 等
- 颜色：`farbe(r; g; b)` 或 `farbe(r; g; b; a)`
- 优先级：控件属性 > 状态样式 > 普通样式 > 主题

## 9. 截图与结构导出

```bash
gestalt abbilden seite.gest --vertraege vertraege \
  -o /tmp/seite.png --struktur /tmp/seite.json
```

结构 JSON 记录每个控件的类型、名称、矩形和可见性，可用于：

- 自动点击测试
- 视觉回归
- 文档配图

## 10. 常见问题

| 现象 | 原因 | 处理 |
| --- | --- | --- |
| 窗口打不开 | 无图形会话 / 权限 | 先用 `abbilden` 验证页面 |
| `gestalt.einzug` | Tab 或缩进不一致 | 只用空格，同级对齐 |
| 控件不显示 | 没有设 `breite`/`höhe` 或被裁剪 | 检查父容器尺寸 |
| 服务调用失败 | 服务未启动或地址错误 | `curl /gesundheit` |
| `berechtigung.anmeldung` | 未登录 | 先调用登录访问并保存 `sitzung` |
| 中文/emoji 缺字 | 字体缺字形 | 换字体或改用受支持字符 |
| 页面切换丢状态 | 状态是页面私有的 | 用 `mit` 传参数或在目标页重建 |

## 11. 性能与限制

- 单 UI 线程；网络在工作线程
- 大表格建议分页/限制行数（0.1 无虚拟化）
- 远程页面、组件、IME、剪贴板、无障碍尚未实现
- 离屏渲染与窗口渲染共用同一布局/绘制路径，结果一致
