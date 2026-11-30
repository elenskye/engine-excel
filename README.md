# engine-excel

Pith、Pomelo 共用的表格引擎（Rust 库 + 给 Agent 的工具包 + 命令行）。App 把 Excel 或 CSV 交进来，拿回带单元格地址的值和公式、查到的行、找到的位置、改好或新建的文件；表格处理只维护这一份，界面、确认卡片、文件权限、业务数据各 App 自己管。

> 现在是 **v0.2.0「读与查」**：能读、能查、能找，带给 Agent 的工具包（`excel_outline`、`excel_read`、`excel_find`）和命令行。改与建在 v0.3。进度见 `ROADMAP.md`，交接见 `HANDOFF.md`，各版本的变化见 `CHANGELOG.md`。

## 现在能做的（v0.2.0）

- **认格式**：.xlsx / .xlsm、CSV / .tsv（编码自己认，GBK、Big5、UTF-16 都行）、.xls / .xlsb / .ods、Excel 2003 的 XML 表格、Numbers（macOS 上借装着的 Numbers 导出）；冒充 .xls 的网页报 `web_page`。
- **概况** `Book::outline` / `excel_outline`：每张表的大小、猜的表头、隐藏、保护、合并、数组公式、不能改的地方、图表页。
- **读与查** `Book::read` / `excel_read`：按物理行号读（大表流式读，读到要的那行就停），`cells` 带地址、写出公式和上次的结果，`table` 是 Markdown 表格；`where` 按条件查（数、日期、百分比按数比，文字不分大小写、简繁、全角半角），太长分段接着读。
- **找** `Book::find` / `excel_find`：整句在一格里，按词在同一行里；交回表名、单元格、表头和行名、同一行的前后文；日期、百分比按显示的找，也能找公式；隐藏的表行列也找、标出来。
- **整张的文字**：`Book::grid`（知识库分段用）、`Book::text`（Pith 取正文用）。

## 之后的版本

- **改与建**（v0.3）：改单元格（样式原样）；增删行（公式、合并格、条件格式跟着移）；新建表；CSV 也能改格子、增删行。写出前独立核对。.xls、.xlsb、.ods、Numbers 只读。
- **公式交给 Excel**：引擎不算公式，写完让 Excel 打开时全量重算，读给模型时标「结果待 Excel 重算」。
- **接入**：先做完功能再接（`docs/decisions/0006`）：Pomelo（v0.6）、Pith（v0.7）。
- **1.0 之前还有**：增删列、增删改名工作表、格式、图表、透视表和表格对象里的数据。

设计见 `docs/design.md`。

## App 怎么引用

钉 tag：

```toml
[dependencies]
engine-excel = { git = "https://github.com/elenskye/engine-excel", tag = "v0.2.0" }
```

工具包怎么接、能覆盖什么、结果和 `data` 的样子见 `docs/toolkit.md`。

## 命令行

```bash
cargo run --bin engine-excel -- tools
cargo run --bin engine-excel -- describe excel_read
cargo run --bin engine-excel -- call excel_read '{"file":"预算.xlsx","sheet":"预算 表","rows":"1-50"}'
cargo run --bin engine-excel -- call excel_find '{"file":"预算.xlsx","query":"房租 3000"}'
```

## 开发

```bash
./scripts/check.sh
```

样本：`cargo run --features samples --example make_samples`（写到 `samples/out/`），借 Excel 转的固定样本见 `samples/README.md`。真实文件的核对：

```bash
ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture
```

加 `ENGINE_EXCEL_NUMBERS=1` 才读 .numbers（会借本机 Numbers 导出）。Linux 编译检查：`cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`。

规则见 `CLAUDE.md`（Codex 读 `AGENTS.md`，是同一份）。
