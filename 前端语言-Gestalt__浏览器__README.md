# Gestalt 浏览器

原生窗口渲染器，不是网页浏览器。

- `可执行程序/gestalt`：运行入口
- `源代码/`：窗口、光栅、排版、事件循环快照
- 完整可构建工程：`../解释器/Rust版/`

```bash
./可执行程序/gestalt abbilden ../../示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege ../../示例/lagerverwaltung/vertraege -o /tmp/lager.png
./可执行程序/gestalt öffnen ../../示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege ../../示例/lagerverwaltung/vertraege --adresse http://127.0.0.1:7878
```

没有 Chromium / WebKit / DOM / CSS / JavaScript。
