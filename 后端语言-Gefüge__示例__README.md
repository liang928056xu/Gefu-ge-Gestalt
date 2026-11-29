# 后端示例

每个目录是一个 Gefüge 工程，包含：

```text
<app>/
├── vorhaben.gef          工程清单
├── hintergrund/          业务逻辑、表、状态机、服务
├── vertraege/            生成的 .schnittstellen.json
└── pruefungen/           语言级测试
```

| 应用 | 展示 |
| --- | --- |
| `lagerverwaltung` | 登录、角色、表、报表、图表 |
| `auftragsverwaltung` | 状态机、版本化更新、冲突 |
| `geraetemonitor` | HTTP 遥测、报警阈值、历史 |
| `datenanalyse` | 统计、相关、回归 |
| `projektbuero` | 项目、任务、版本、甘特 |
| `nativ` | 原生编译的最小程序 |
| `nativdienst` | 两个 HTTP 访问 |

```bash
./可执行程序/gefuege ausführen 示例/lagerverwaltung/hintergrund/hauptwerk.gef \
  --werk Initialisieren --datenbank /tmp/lager.db
```

C 版把 `--datenbank` 换成 `--daten /tmp/lager.json`，其余源码不变。
