# Gefüge Rust 实现

完整后端实现：词法、语法、静态类型检查、契约、解释器、SQLite、HTTP 服务、
Cranelift 原生编译。

```bash
cargo build --release
./target/release/gefuege version
./target/release/gefuege ausführen ../../../示例/nativ/fakultaet.gef
```

- `gefuege/`：编译器与解释器
- `gemeinsam/`：线协议与契约结构
- 发布二进制：`../../../可执行程序/gefuege`

需要 Rust 1.85+（Edition 2024）与 C 链接器；SQLite 由 `rusqlite` 捆绑。
