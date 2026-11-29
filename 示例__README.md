# 示例应用

五个完整应用，每个都同时包含后端（`.gef`）和界面（`.gest`）：

| 目录 | 内容 | 登录 |
| --- | --- | --- |
| `lagerverwaltung` | 仓库、登录、角色、报表、图表 | `admin` / `gefuege2026`，`lager` / `lager2026` |
| `auftragsverwaltung` | 状态机、版本化更新、冲突 | `admin` / `gefuege2026` |
| `geraetemonitor` | HTTP 遥测、报警阈值、实时曲线 | `admin` / `gefuege2026` |
| `datenanalyse` | 统计、相关、回归、散点图 | `admin` / `gefuege2026` |
| `projektbuero` | 项目、任务、角色、甘特 | `admin` / `gefuege2026` |

另有小示例：

- `nativ/`：整数阶乘（可原生编译）
- `nativdienst/`：两个 HTTP 访问
- `modbus/`、`mqtt/`、`seriell/`：协议客户端示例

## 运行一个应用

```bash
# 1. 初始化 SQLite
./可执行程序/gefuege ausführen 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank /tmp/lager.db

# 2. 启动服务
./可执行程序/gefuege dienst 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --datenbank /tmp/lager.db --adresse 127.0.0.1:7878

# 3. 打开界面（另开终端）
./可执行程序/gestalt öffnen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege \
  --adresse http://127.0.0.1:7878
```

没有显示器时：

```bash
./可执行程序/gestalt abbilden 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege -o /tmp/lager.png
```

## C 版后端

```bash
./可执行程序/gefuege-c 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --daten /tmp/lager.json
./可执行程序/gefuege-c dienst 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --adresse 127.0.0.1:7878 --daten /tmp/lager.json
```

同一套 Gestalt 界面可直接连接 C 服务。
