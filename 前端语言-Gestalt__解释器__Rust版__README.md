# Gestalt Rust 实现

Gestalt 的 lexer、parser、校验、IR、布局与服务调用都在 `gestalt/`。
窗口与渲染在 `浏览器/`，本地窗口库为 `minifb/`。

```bash
cargo build --release
./target/release/gestalt prüfen ../../../示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege ../../../示例/lagerverwaltung/vertraege
```

发布二进制：`../../../可执行程序/gestalt`。
