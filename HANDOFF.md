# HANDOFF

更新：2026-11-27 · v0.2.0 Phase 1–2 · 本机 Claude（站主让本机 Claude 直接做，没经 Codex）

> 准则更新（2026-11-27）：`CLAUDE.md`「二」末尾加了「改用到的引擎」（总仓库 `docs/decisions/0009`）。用到别的引擎就能直接改它、照它的规矩提交和打 tag，动之前读它的 `CLAUDE.md`；改它已有的接口先问站主。

## 现在在哪

v0.2.0「读与查」的 Phase 1（骨架、样本与对照）、Phase 2（读 .xlsx）做完，两笔 commit，没打 tag（Phase 6 收尾才发）。能用的接口：`Book::open`、`Book::outline`、`Book::sheet`、每张表的行和格子、`Sheet::line`（带地址的读法）、表头的猜法、`verify::against_calamine`。下一步 Phase 3「读与查」。

### Phase 1

- 依赖（`Cargo.toml`，登记 `THIRD_PARTY.md`）：zip 9.8、quick-xml 0.42、calamine 0.38、encoding_rs、chardetng、serde；版本号改成 0.2.0。
- `src/samples.rs`（feature `samples`）：Pomelo 的 `sample_xlsx`、Pith 的 `platform_xlsx` 原样搬来，再拼 `kinds`、`structure`、`date1904`、`recalc`、`markers`、`odd`、`empty`、三份坏文件、11 份 CSV、现拼的大表 `big_xlsx`。清单和每份测什么见 `samples/README.md`。`examples/make_samples` 写到 `samples/out/`。
- 固定样本 `samples/fixed/`（21 份，提交）：`scripts/fixed-samples.sh` 借本机 Excel 16.115.2 把 5 份样本各另存成 Excel 存的 .xlsx、.xls、.xlsb、.ods，外加加了打开密码的 `locked.xlsx`（测试密码 `engine-excel-test`）。Pomelo 的 `budget` Excel 要修复才打得开，不转。文件里带着 Excel 写的作者名，站主定原样提交。
- 旧代码对照：`tests/baseline/` 原样复制 Pomelo（b35b3f6）`excel.rs` 的读、`office.rs` 的表格部分，Pith（7405d78）`content.rs` 的表格和 CSV，垫片只有 `shim.rs` 和 `tests/baseline.rs` 里几个空模块；`cargo fmt` 跳过它们，和原文件逐字节一样。样本的输出存在 `tests/fixtures/baseline/`（44 份），真实文件的在 `local/baseline/`。
- 公开的真实样本（站主同意下载）：`local/` 下 39 份、47 MB，来源和许可在 `local/SOURCES.md`。`scripts/check.sh` 加了 `samples` 那种配置。

### Phase 2

- `src/xlsx.rs`：读 .xlsx / .xlsm。按关系找工作簿、共享字符串、样式和各表；共享字符串（富文本、注音、`_x000D_`）、样式（只认 `<numFmts>` 里的）、日期（1900 / 1904、1900 年的闰年错照 Excel 显示）、百分比、`t="d"`、公式（共享公式先记主格再平移、数组公式范围、`_xlfn.`）、「结果待 Excel 重算」（没存结果或整份 `fullCalcOnLoad`）、隐藏的行列和表、保护、合并、不能增删行的原因（图表、批注、表格对象、透视表、扩展内容）、图表页、宏表；每个部件解压后的上限、`Cancel` 每 1000 行查一次。
- `src/book.rs`（`Book`、`Sheet`、`Row`、`Outline`、表头的猜法）、`src/value.rs`（`Value`、`Cell`、日期和数字的写法、数字格式的分类）、`src/sniff.rs`（按内容认格式，加了密码的报 `locked`）、`src/error.rs`（`Error`，中文 `Display`，`kind()`）、`src/addr.rs`、`src/formula.rs`（搬 Pomelo 的 `rewrite`、`translate`）、`src/cancel.rs`、`src/verify.rs`（calamine 逐格比值和公式）。
- 定下的做法写在 `docs/decisions/0002-read-model.md`；`docs/design.md` §2、§3、§9、§11 跟着改了。和 Pomelo 有意不同的地方写在 `tests/fixtures/baseline/DIFF.md`。

## 测试

- `./scripts/check.sh`：通过（`cargo fmt --check`；不带 feature 的 `cargo test`、clippy；`--features samples` 的 `cargo test`、clippy）。单元测试 10 个，集成测试：`baseline` 1 个（+1 个手动），`read` 9 个，`real` 手动 1 个，文档测试 1 个。
- `cargo check --target aarch64-unknown-linux-gnu --all-targets --features samples`：通过。
- 样本：每份 .xlsx（含 Excel 存的 5 份）每一格和 calamine 一样（`odd.xlsx` 例外：calamine 只在默认位置找共享字符串，它读不了，本引擎读得了）；和 Pomelo 逐字段比，差别只有 `tests/read.rs` 的 `EXPECTED` 列的那几条。
- 真实文件（`ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture`，报告 `local/real-report.txt`）：17 份 .xlsx 都读了，和 calamine 对不上 **0 处**；3 份加密的报 `locked`；19 份 CSV、.xls、.xlsb、.ods、Numbers 报「还不支持」（Phase 4）。和 Pomelo 的读法不同 1047 行，全是三种有意的：`31001.0` 写成 `31001`、Excel 原样写的 `\r\n`、很长的小数（DIFF.md）。另外 Pomelo 打不开有图表页的 `WithChartSheet.xlsx`。最大的 AdventureWorks（14 MB、245 万格）release 下读 1.3 秒。

## 这轮发现的

- **真实文件才抓到的两个错**：① `<dxfs>`（表格样式的差异格式）把 14 号格式重定义成 `0.00%`，读格子时算进去，日期就成了 `4291700%`（AdventureWorks）——现在只认 `<numFmts>`，样本里也加了这种。② Excel 把格子里的换行原样写成 `\r\n`，要照 XML 的规矩统一成 `\n`（Excel 存的 `kinds.xlsx`）。
- **Pomelo 旧代码的错**（接 Pomelo 时一起消失）：有图表页的工作簿整份打不开；1900-03-01 之前的日期差一天；共享字符串不在默认位置就全空。
- **借 Excel 的坑**（写进 `samples/README.md` 和脚本注释）：Excel 沙盒每份文件要一次「Grant Access」；另存的路径要在 `tell` 外面换成冒号路径；.ods 用格式号 60。

## 未完成、已知问题

- Phase 3：`read` 的 `cells` / `table` 视图、`rows` / `columns` / `where`、`limit` / `max_chars` / `next`、`grid`、`text`；10 万行的时间和内存还没量（AdventureWorks 只量了时间）。
- 读的结构只为读，不留原 XML；v0.3 改文件时另搬 Pomelo 那套保原样的（决定 0002）。
- 空表不列合并的格子（`57893-many-merges.xlsx` 只有合并、没有内容，outline 写「空的」）。
- 下载的 CSV 里有两份编码没粗查清（`local/SOURCES.md` 末尾），Phase 4 用编码识别核对。
- Phase 4 可能要问站主的：国内不少网站下载的 `.xls` 其实是 HTML 表格或 Excel 2003 的 XML，要不要也认（现在报「不是表格」）。
- Phase 5 要等 engine-core 发 v0.2.0 的 tag（engine-core 现在还只有 v0.1.0 的提交）。

## 等你

1. **push**：这一轮的两笔 commit（见对话），`git push`。
2. **你自己的真实表格副本**（不急，有就更好）：照 v0.1.0 的说明放进 `local/xlsx`、`local/csv`、`local/old`（公开样本已经在里面的子目录，不冲突）。放了以后跑上面「真实文件」那条命令，或让我跑。
3. **Numbers**（不急，Phase 4 用）：这台 Mac 没装 Numbers。要读 .numbers 就在 App Store 装 Numbers（免费）；不装，引擎就说明读不了。
4. **CSV 要不要能改**（不急，v0.3 开工前定）：推荐 v0.3 顺带做，编码、分隔符、换行照旧。

## 下一轮

v0.2.0 Phase 3「读与查」（Codex 或本机 Claude）：

> 读 AGENTS.md、HANDOFF.md、ROADMAP.md「v0.2.0」Phase 3、docs/design.md §2、§3、§5、docs/decisions/0002；在 `Book` 上做 `read`（`cells`、`table` 两种视图；`rows`、`columns`、`where`；`limit`、`max_chars`、`next`）、`grid`、`text`；`Cancel` 逐行查；搬 Pomelo `office.rs` 的 `table_query`、Pith `content.rs` 的 `sheet_text` 的行为，和 `tests/fixtures/baseline/` 里它们的输出逐字段比，差别写进 DIFF.md；用 `samples::big_xlsx(100_000, 10)` 和 `local/xlsx/big/` 量时间和内存，定要不要流式读（写成决定）。做完写 HANDOFF。
