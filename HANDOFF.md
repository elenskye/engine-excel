# HANDOFF

更新：2026-11-28 · v0.2.0 Phase 3 · 本机 Claude（站主让本机 Claude 直接做 Phase 3、4，决策点用提问问）

## 现在在哪

v0.2.0「读与查」Phase 1–3 做完，没打 tag（Phase 6 收尾才发）。Phase 3 改成了**流式读**（站主定，`docs/decisions/0003`）：`Book::open` 只读工作簿、样式、共享字符串，格子要用时边解压边读，读到要的那行就停。下一步 Phase 4「CSV 和旧格式」。

能用的接口：`Book::open`、`book.sheets`（`SheetInfo`）、`outline()?`、`read(&Read)?`（`cells` / `table` 视图；`rows`、`columns`、`where`、`limit`、`max_chars`、`next`、`header_row`）、`grid()?`（+ `markdown_header`、`markdown_row`）、`text()?`、`sheet()?` / `sheet_at()?`（整张读进来）、`Row::line()`、`verify::against_calamine`。

### Phase 3 做了什么

- `src/xlsx.rs`：改成流式。`Xlsx::open` 只读工作簿、关系、样式和共享字符串（共享字符串也边解压边读）；`scan` 用 quick-xml 的缓冲读法读 zip 条目，一行一行交出来；`from` 前面的行只略读（记共享公式的主格、数组公式）；停下以后按字节找 `</sheetData>`（`memchr`）再读表尾（合并、保护、图表这些）；解压超过上限（防压缩炸弹，声明的大小可能是假的）在读的时候数着报。每格的属性不再分配字符串。
- `src/scan.rs`（`Flow`、`Scanned`）；`src/book.rs`：`Book` 带格子的来源和每张表的表头表尾缓存（`OnceLock`），`SheetInfo`、`Frame`、`guess_header`、`Row::line`/`label`/`header`；`Book::sheet` 交读好的 `Sheet`，`outline` 交 `Result`。
- `src/read.rs`：`Read`（能从 JSON 读，Phase 5 的工具参数）、`View`、`Cond`、`Op`、`Rows`、`Grid`、`GridRow`；`read`、`grid`、`text`；行号范围、列（列名 / 字母 / 范围混着写）、条件（数、日期、百分比、文字；不写列的是任何一格）、分页（截在行边上，写出来超了从后面去行）、说明行（范围、表头、合并、数组公式、隐藏的列、保护、不能增删行、整份重算）。
- `src/error.rs` 加 `BadCondition`（`bad_condition`）。`Cargo.toml` 加 `memchr`（登记 `THIRD_PARTY.md`，quick-xml 本来就用它）。
- `examples/measure.rs`：量各种读法的时间（内存用 `/usr/bin/time -l`）。
- 测试：`tests/query.rs`（10 个：两种视图、行号和列、条件、分页、从共享公式主格下面起读、流式和整张读每张表每行一样、grid 和 text、和 Pomelo `read_rows` 逐行比、和 `read_table` / `table_query` / `sheet_text` 逐格比）；`tests/common/mod.rs`（共用的对照读法、`EXPECTED`、差别归类）；`tests/read.rs`、`tests/real.rs` 跟着新接口改，`real.rs` 加了流式读和旧表格输出的核对。
- 文档：`docs/decisions/0003-streaming-read.md`（新）、`0002` 加两句；`docs/design.md` §1（`bad_condition`）、§2、§3、§5、§11；`tests/fixtures/baseline/DIFF.md` 加 Phase 3 一节；`samples/README.md`；`ROADMAP.md`（Phase 3 完成，Phase 4 的计划写上了 engine-core v0.3.0）。

### 10 万行的数字（release，M3 Pro，`examples/measure.rs`）

| | 10 万行 × 10 列（4.8 MB） | AdventureWorks（14 MB、245 万格） |
| --- | --- | --- |
| Phase 2 整张读进内存 | 0.56 秒，峰值 140 MB | 1.2 秒，峰值 319 MB |
| 打开 | 1 毫秒 | 69 毫秒 |
| 读前 200 行 | 21 毫秒，13 MB | 13 毫秒，41 MB |
| 读最后 200 行 | 250 毫秒，13 MB | 120 毫秒，41 MB |
| 按条件查整张表 | 440 毫秒，13 MB | 190 毫秒，41 MB |
| outline | 425 毫秒，12 MB | 750 毫秒，41 MB |
| 整张读进来 | 430 毫秒，96 MB | 180 毫秒，83 MB |

## 测试

- `./scripts/check.sh`：通过（fmt；不带 feature、`--features samples` 两种配置的 `cargo test` 和 `clippy -D warnings`）。单元测试 14 个；集成测试 `baseline` 1（+1 手动）、`query` 10、`read` 9、`real` 手动 1；文档测试 1。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过。
- 真实文件（`ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture`，报告 `local/real-report.txt`）：17 份 .xlsx，和 calamine 对不上 0 处；流式读（每张表开头、中间、最后几行）和整张读不一样 0 处；`grid`、`text` 和 Pomelo `read_table`、Pith `sheet_text` 的旧输出逐格比，归不了类的 0 处（归了类的：日期 6624、百分比 245842、数字 1280、布尔 80、换行 77、左边多空列 2 张表）。

## 未完成、已知问题

- Phase 4：CSV（编码收进 engine-core v0.3.0、engine-txt 换过去）、.xls / .xlsb / .ods（calamine）、Excel 2003 XML、HTML 冒充的 .xls、Numbers（借本机 Numbers 导出）。
- 文件里的行没照从上到下排时（Excel 不会这样写），流式读按文件里的顺序交，按行号读到范围尽头就停，可能漏掉排在后面的行。`Book::sheet` 也不再排序。
- 读的结构只为读，不留原 XML；v0.3 改文件时另搬 Pomelo 那套保原样的（决定 0002）。
- 空表不列合并的格子（`57893-many-merges.xlsx`）。

## 等你

1. **push**：这一轮的 commit（见对话），`git push`。
2. 你自己的真实表格副本（不急）：照 v0.1.0 的说明放进 `local/xlsx`、`local/csv`、`local/old`。
3. CSV 要不要能改（不急，v0.3 开工前定）：推荐 v0.3 顺带做。

## 下一轮

Phase 4「CSV 和旧格式」（本机 Claude 接着做）：读 engine-core、engine-txt 的 `CLAUDE.md`、`HANDOFF.md`、`ROADMAP.md`；把 engine-txt `src/encoding.rs` 搬进 engine-core（feature `encoding`），engine-core 发 v0.3.0；本引擎依赖它读 CSV；engine-txt 换成 engine-core 的；calamine 读 .xls / .xlsb / .ods；Excel 2003 XML；HTML 报「是网页」；Numbers 借本机 Numbers 导出（写成决定 0004）。
