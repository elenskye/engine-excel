# engine-excel

Pith、Pomelo 共用的表格引擎（Rust 库 + 给 Agent 的工具包 + 命令行）。App 把 Excel 或 CSV 交进来，拿回带单元格地址的值和公式、查到的行、找到的位置、改好或新建的文件；表格处理只维护这一份，界面、确认卡片、文件权限、业务数据各 App 自己管。

> 现在是 **v0.1.0**：只有计划和骨架，还没有可用的接口。下一步 v0.2.0「读与查」。进度见 `ROADMAP.md`，交接见 `HANDOFF.md`。

## 要做到的

- **读**：值、公式和上次的结果、日期和百分比，按单元格地址给模型；表头、合并的格子、不能改的地方先说清。
- **查**：大表按行号、按条件取，太长分段接着取。
- **找**：`excel_find`，一个词或一句话，交回表名、单元格地址、这一格的列名和行名、前后文。
- **改与建**：改单元格（样式原样）；增删行（公式、合并格、条件格式跟着移）；新建表。写出前独立核对。
- **公式交给 Excel**：引擎不算公式，写完让 Excel 打开时全量重算，读给模型时标「结果待 Excel 重算」。
- **1.0 之前还有**：增删列、增删改名工作表、格式、图表、透视表和表格对象里的数据。
- CSV（猜编码和分隔符）能读；.xls、.xlsb、.ods、Numbers 只读。

设计见 `docs/design.md`。

## App 怎么引用

钉 tag（发了第一个版本以后）：

```toml
[dependencies]
engine-excel = { git = "https://github.com/elenskye/engine-excel", tag = "v0.2.0" }
```

## 开发

```bash
./scripts/check.sh
```

规则见 `CLAUDE.md`（Codex 读 `AGENTS.md`，是同一份）。
