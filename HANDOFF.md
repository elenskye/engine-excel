# HANDOFF

更新：2026-11-28 · v0.2.0 Phase 3、4 · 本机 Claude（站主让本机 Claude 直接做 Phase 3、4，决策点用提问问）

> 准则更新（2026-11-28）：「五」加了「花钱的规矩」（一次超过 $0.5 或算不出、这个服务 24 小时合计超过 $5 才问站主，按服务分开，引擎算、引擎记共用账本，总仓库 `docs/decisions/0011`）和「清理」（`./scripts/clean.sh`：开工、每轮 commit 之后、发版打 tag 之后三档，中间产物放 `local/runs/v<版本>/`、`local/tmp/`，`0013`）；「三」加了「引擎带的大文件」（App 用 `cp -c` 放一份 APFS 克隆，`0012`）。共用的代码是 engine-core v0.4.0 的 `spend` 和 `engine-clean`。本引擎：钉 engine-core v0.4.0（tag 没推，仍指本机 `../engine-core`，`Cargo.toml` 注释已改），加了 `scripts/clean.sh` 和开工钩子，`./scripts/check.sh` 通过（2026-11-28，在总仓库的会话里做的）。`local/baseline/`、`local/real-report.txt` 每次覆盖，留在原处、不归清理管。本引擎没有付费调用、没有大文件。

## 现在在哪

v0.2.0「读与查」Phase 1–4 做完，没打 tag（Phase 6 收尾才发）。下一步 Phase 5「工具包和 find」。

- Phase 3：**流式读**（站主定，`docs/decisions/0003`）和读与查：`read`（`cells` / `table`；`rows`、`columns`、`where`、`limit`、`max_chars`、`next`、`header_row`）、`grid`、`text`。
- Phase 4：**CSV**（编码用 engine-core v0.3.0 的，站主定）、**.xls / .xlsb / .ods**（calamine）、**Excel 2003 XML**（自己读）、**冒充 .xls 的网页**报 `web_page`（站主定）、**Numbers**（借本机 Numbers 导出，站主装了、点掉了第一次控制的窗口，真跑过）。定下的做法：`docs/decisions/0004`。
- 跨仓库：engine-core **v0.3.0**（加 feature `encoding`，从 engine-txt 搬来，打了 tag）；engine-txt 换成用它的（站主同意改），一笔 commit，它的 Phase 3 照旧等站主。

能用的接口：`Book::open`（认 .xlsx/.xlsm、CSV、.xls/.xlsb/.ods、Excel 2003 XML、.numbers）、`book.sheets`、`book.csv`、`outline()?`、`read(&Read)?`、`grid()?` / `grid_at()?`（+ `markdown_header`、`markdown_row`）、`text()?`、`sheet()?` / `sheet_at()?`、`Row::line()`、`numbers::installed()`、`verify::against_calamine`。

### Phase 3（commit `6e28d6f`）

- `src/xlsx.rs` 流式：打开只读工作簿、关系、样式、共享字符串；表的格子边解压边读，`from` 前面的行只略读（记共享公式的主格、数组公式），停下后按字节找 `</sheetData>`（`memchr`）读表尾；解压时数着字节防压缩炸弹。`src/scan.rs`、`src/book.rs`（`SheetInfo`、`Frame` 缓存、`guess_header`）、`src/read.rs`（`Read`、`Cond`、`Op`、`View`、`Rows`、`Grid`）、`Error::BadCondition`。
- 10 万行的数字见 `docs/decisions/0003`：读前 200 行 21 毫秒、峰值 13 MB（原来整张读 0.56 秒、140 MB）；AdventureWorks（245 万格）读前 200 行 13 毫秒、41 MB（原来 1.2 秒、319 MB）。

### Phase 4（commit `27921b3`；Numbers 真跑和固定样本在后面一笔）

- `src/csv.rs`：engine-core 的 `decode`；分隔符和引号照 Pith `csv_rows`；值都是文字；行号是第几条记录；流式解析。`CsvInfo`（编码、分隔符、换行）在 `Book.csv`、`Outline.csv`。`text()` 读 CSV 时不写表名（照 Pith）。
- `src/old.rs`：calamine 读 .xls、.xlsb、.ods（值、日期、1904 年起算、表的种类和隐藏、.xls 的合并格、加了密码的 .xls 报 `locked`）；公式只给 .ods 的（OpenFormula 换成 Excel 写法、错误结果是错误），**.xls、.xlsb 的公式 calamine 解错（`B6>100` 解成 `B6>=100`、跨表引用指错格子），只给结果**，outline 写明。
- `src/xml2003.rs`：Excel 2003 XML（样式里的日期 / 百分比 / 时间、R1C1 公式换成 A1、合并、隐藏的行列和表、保护、富文本、gb2312 声明）。
- `src/sniff.rs`：认 Excel 2003 XML（`Format::Xml2003`）和网页（`Error::WebPage`，`web_page`）。
- `src/numbers.rs`（macOS）：按 bundle id 找 Numbers（新版叫「Numbers Creator Studio」，`com.apple.Numbers`；旧版 `com.apple.iWork.Numbers`），`osascript` 打开、导出成 Excel、关掉不存、原来没开着的就退出，最多等两分钟、能取消；`Error::NumbersFailed`（`numbers_failed`）。导出时不要 Numbers 加的摘要工作表（`exclude summary worksheet`）。非 Mac 交 `Unsupported`。`scripts/numbers-samples.sh` 借 Numbers 做固定样本（`samples/fixed/` 的 `platform`、`structure`、`date1904` `.numbers`，每份约 600 KB，里面只有文档 UUID、没有用户名）。
- `src/value.rs` 加 `iso_serial`（Excel 写的 ISO 日期、`1899-12-31T06:00` 这种只有时间的、1900 年 3 月以前的、`1900-02-29`）。`Error::BadEncodingName`（`bad_args`）。
- `Cargo.toml`：依赖 engine-core v0.3.0（feature `encoding`），**tag 没推上去之前指本机 `../engine-core`**（还没推的 tag 用不了 `[patch]`，Cargo 会去 GitHub 找）；去掉 `chardetng`；`rust-version` 1.85 → 1.88（`zip` 9 本来就要 1.88），clippy 跟着要的 `if let` 链改了几处旧代码（行为不变）。
- 样本：`old/report2003.xls`、`old/gbk2003.xml`、`web/table.xls`、`web/single-file.xls`（旧代码对照跟着存了四份）。
- 测试：`tests/formats.rs`（8 个，1 个手动）：每种编码的 CSV 读出一样、Big5 不乱码；CSV 的表名、值、查询、指定编码、编码名写错、二进制冒充；**Pith `csv_rows` / `encodings`、Pomelo `parse_csv` 的测试照样过**（`src/csv.rs` 里另有一份只比格子的）；**.xls、.xlsb、.ods 和它们的 .xlsx 原件逐格比值**（438 格，不一样的 3 格都列在 `OLD_EXPECTED`）；.ods 公式、.xls 只给结果、1904、1900 年的闰年错；Excel 2003 XML；网页；Numbers（手动）。`tests/common/mod.rs` 的 `compare_with_old` 把 CSV、旧格式也和旧代码逐格比（`same_as_old_tables`、`tests/real.rs` 共用）。
- 文档：`docs/decisions/0004-csv-and-old-formats.md`（新）、`docs/design.md` §1（`web_page`、`numbers_failed`）、§2、§6、§10、§11；`tests/fixtures/baseline/DIFF.md` 加 Phase 4 一节；`samples/README.md`；`THIRD_PARTY.md`；`ROADMAP.md`；总仓库 `ROADMAP.md`。

## 测试

- `./scripts/check.sh`：**通过**（fmt；不带 feature、`--features samples` 两组 `cargo test` 和 `clippy -D warnings`）。单元测试 20 个；集成测试 `baseline` 1（+1 手动）、`formats` 7（+1 手动）、`query` 10、`read` 9、`real` 手动 1；文档测试 1。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：**通过**。
- 真实文件（`ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture`，报告 `local/real-report.txt`）：39 份里读了 34 份（17 份 .xlsx、11 份 CSV、3 份 .xls、2 份 .ods、2 份 .xlsb），3 份加了密码的报 `locked`，2 份 .numbers 没跑（要 `ENGINE_EXCEL_NUMBERS=1`）。.xlsx 和 calamine 对不上 0 处；流式读和整张读不一样 0 处；和旧代码（Pomelo `read_table` / `table_query`、Pith `sheet_text` / `csv_rows`）逐格比，归不了类的 0 处。
- 上一轮留下的两份编码没查清的 CSV：`2_MDC_to_ADRG_GB2312.csv` 其实是合法的 UTF-8（文件名说的不对）；`OpenDataFilesList.csv` 是 Big5（按 GB18030 解是乱码，Pith 原来就这样错）。
- engine-core v0.3.0：它的 `check.sh`（两组）、Linux 编译通过。engine-txt 换过去以后：它的 `check.sh`、`real_files`（9 个）、Linux 编译通过。
- Numbers（`ENGINE_EXCEL_NUMBERS=1 cargo test --features samples --test formats -- --ignored numbers --nocapture`）：**通过**。三份固定样本借 Numbers 导出读回，每张表的值和 .xlsx 原件一样（按表名对：Numbers 导入时丢掉很隐藏的表和保护）；公开样本 `test-1.numbers`、`test-formats.numbers` 读得出；一份约 1.7 秒。真实文件那条加 `ENGINE_EXCEL_NUMBERS=1` 后 39 份读了 36 份（只剩 3 份加了密码的）。

## 未完成、已知问题

- Numbers：第一次被控制时有一个窗口要站主点，点之前 Numbers 打开文件会一直卡着（两分钟后报 `numbers_failed`，提示先打开 Numbers 点掉）。换一台 Mac、重装 Numbers 时会再来一次。
- .xls、.xlsb、.ods 读不到百分比格式（写成 0.125）、隐藏的行列、保护；.xlsb、.ods 读不到合并格；.xls、.xlsb 不给公式（`docs/decisions/0004`）。
- 文件里的行没照从上到下排时（Excel 不会这样写），流式读按文件里的顺序交，按行号读可能漏掉排在后面的行。
- 读的结构只为读，不留原 XML；v0.3 改文件时另搬 Pomelo 那套保原样的（决定 0002）。
- 空表不列合并的格子（`57893-many-merges.xlsx`）。

## 等你

1. **push，先推 engine-core**（engine-txt、engine-excel 钉它的 v0.3.0）：
   ```bash
   cd ~/Documents/GitHub/personal-engine-studio/engine-core && git push origin main --tags
   ```
   再推 engine-txt、engine-excel、总仓库（各自 `git push`）。推完以后 engine-txt、engine-excel 的 `Cargo.toml` 里 engine-core 换回 git tag（注释里写着），我下一轮做。
2. CSV 要不要能改（不急，v0.3 开工前定）：推荐 v0.3 顺带做。

## 下一轮

1. engine-core 的 tag 推上去以后：engine-excel、engine-txt 的 engine-core 换回 git tag。
2. Phase 5「工具包和 find」：钉 engine-core v0.3.0；`tools/excel_outline.json`、`excel_read.json`、`excel_find.json`；`Toolkit`；命令行；`excel_find`；`where` 的文字比较换成 engine-core 的归一化；`docs/toolkit.md`。
