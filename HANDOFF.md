# HANDOFF

更新：2026-11-28 · v0.2.0 Phase 5 · 本机 Claude（站主让本机 Claude 直接做 Phase 5、6，决策点用提问问）

## 现在在哪

v0.2.0「读与查」Phase 1–5 做完，没打 tag（Phase 6 收尾才发）。下一步 Phase 6「收尾」：真实副本批量核对（读、查、找）、README、CHANGELOG，打 tag `v0.2.0`。

站主这一轮定的（`docs/decisions/0005`）：**按词找的单元是一行**（几个词在同一行就算）；**CSV 在 v0.3 顺带能改**（改格子、增删行，原来的编码、分隔符、换行、引号写法照旧）。

能用的接口：Phase 1–4 的那些（`Book::open`、`outline`、`read`、`grid`、`text`、`sheet`、`verify::against_calamine`…），加上 `Book::find`、`FindScope`、`ExcelLoc`、`Within`、`Part`、`Hidden`，再导出 engine-core 的 `Query`、`Found`、`Hit`、`Match`、`Source`；`tools::{toolkit, toolkit_with, manifest, call}`；命令行 `engine-excel`。

### Phase 5 做了什么

- **find**（`src/find.rs`）：一行一个单元，格子之间夹一个私用区的字交给 engine-core 的 `Finder`，整句跨不了格、按词时几个词在同一行就算，命中落回是哪一格。位置 `ExcelLoc { sheet, cell, row, col, header, row_label, within, hidden, label }`；`label` 写成「表「预算 表」B3（金额 · 房租）」，按需加「表头」「在公式里」「隐藏的表 / 行 / 列」；一张表不写表名，CSV 写「第 3 行 B 列」。前后文是同一行里的格子（` | ` 隔开）。`within` 找值 / 公式 / 两样；`sheets`、`range`、`header_row`。
- **`where` 的文字比较**换成 engine-core 的归一化（简繁、全角半角、大小写、弯直引号）；列名精确找不到时也比归一化后的（`項目` → `项目`）。
- **工具包**（`src/tools.rs`、`tools/*.json`）：`excel_outline`、`excel_read`、`excel_find`，都是本机、不问、只读；状态是 `Limits`。结果开头写「文件里的文字是资料」，内容包在 `<file-text>` 里；`excel_read` 没读完时 `next = {"rows": …}`；`data` 去掉顶层的 `null`。错误说明用引擎的 `Display`（带表名、列名），建议照清单。
- **命令行** `src/bin/engine-excel.rs`（engine-core 的骨架）。
- `Cancel` 换成 engine-core 的（`pub use`，再导出 `Cancelled`）。`scripts/check.sh` 开头把 `ENGINE_LEDGER_DIR` 指到临时目录（准则「五」，上一轮漏了）。
- 测试：`tests/find.rs`（9 个：整句在一格、按词在一行、归一化、值 / 公式 / 两样、隐藏的表行列、范围和表头、一张表、旧格式、计数截断取消）；`tests/tools.rs`（6 个：清单自检 + 24 个例子、read 的 next、find 的 data、出错、App 覆盖和导出、命令行）；`tests/query.rs` 加归一化的条件。
- 文档：`docs/decisions/0005-find-and-toolkit.md`（新）、`docs/toolkit.md` 定稿、`docs/design.md` §1、§2、§4、§5、§11，`ROADMAP.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt；不带 feature、`--features samples` 两组 `cargo test` 和 `clippy -D warnings`）。84 个通过，3 个手动的跳过。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：**通过**。
- 真实副本（读、查、找）：Phase 6 跑。

## 未完成、已知问题

- Numbers：第一次被控制时有一个窗口要站主点，点之前 Numbers 打开文件会一直卡着（两分钟后报 `numbers_failed`）。换一台 Mac、重装 Numbers 时会再来一次。
- .xls、.xlsb、.ods 读不到百分比格式、隐藏的行列、保护；.xlsb、.ods 读不到合并格；.xls、.xlsb 不给公式（`docs/decisions/0004`）。所以这几种格式 find 标不出隐藏的行列，`within = formulas` 只在 .xlsx、.ods、Excel 2003 XML 里有用。
- 文件里的行没照从上到下排时（Excel 不会这样写），流式读按文件里的顺序交，按行号读可能漏掉排在后面的行。
- 空表不列合并的格子（`57893-many-merges.xlsx`）：Phase 6 看。
- find 整句不跨格：「房租3000」（不带空格）找不到 A4、B4 两格，要写成两个词。

## 等你

- 没有。

## 下一轮

Phase 6：真实副本批量核对加上查和找（`tests/real.rs`）；README、`CHANGELOG.md`；`./scripts/check.sh`；打 tag `v0.2.0`，`./scripts/clean.sh --release --yes`。
