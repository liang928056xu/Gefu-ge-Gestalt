# 界面示例

每个应用包含：

```text
<app>/
├── oberflaeche/*.gest    页面
├── gestaltung/*.gest     命名样式
├── vertraege/*.json      后端契约
└── ressourcen/           图片等资源
```

| 应用 | 展示 |
| --- | --- |
| `lagerverwaltung` | 登录、表格、报表、折线图、导航 |
| `auftragsverwaltung` | 表单、状态、版本冲突提示 |
| `geraetemonitor` | 实时曲线、定时刷新、状态色 |
| `datenanalyse` | 统计卡片、散点图、回归结果 |
| `projektbuero` | 项目树、任务表、甘特图 |

```bash
./可执行程序/gestalt prüfen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege

./可执行程序/gestalt abbilden 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege -o /tmp/lager.png

./可执行程序/gestalt öffnen 示例/lagerverwaltung/oberflaeche/lager.gest \
  --vertraege 示例/lagerverwaltung/vertraege \
  --adresse http://127.0.0.1:7878
```

界面需要对应的 Gefüge 服务；示例工程见仓库根目录 `示例/`。
