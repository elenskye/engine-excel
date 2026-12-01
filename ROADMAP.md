# ROADMAP

现在：**v0.2.2**（2026-12-01，tag `v0.2.2`）只改钉 engine-core `v0.5.1`（find 查询那头带横线时找不到），别的照旧。上一版：**v0.2.0 读与查发版**（tag `v0.2.0`，2026-11-28，站主让本机 Claude 直接做）：样本、旧代码对照、读 .xlsx、流式的读与查、CSV 和旧格式、工具包和 find，真实副本批量核对过。下一步 v0.3.0「改与建」：先把大纲细化成 Phase 表，站主看过再做。

**先做完引擎，再接 App**（站主 2026-11-30 定，`docs/decisions/0006`，总仓库 `0016`）：v0.3–v0.5 把功能做完，v0.6 接 Pomelo、v0.7 接 Pith；接入时引擎只补接口、修 Bug，不加新功能。

分工见 `CLAUDE.md`「二」：Codex 在本机实施，本机 Claude 审核、commit、打 tag。设计见 `docs/design.md`，范围见 `docs/decisions/0001`。

## 版本表

| 版本 | 内容 | 在哪个仓库 | 状态 |
| --- | --- | --- | --- |
| v0.1.0 | 计划、设计稿、骨架 | engine-excel | 完成（没打 tag） |
| v0.2.0 | **读与查**：值、公式和上次的结果、日期和百分比；大表按需查（按行号、按条件）；CSV（编码、分隔符）；.xls、.xlsb、.ods、Numbers 只读；`excel_find`（表名 + 单元格 + 表头）；工具包和命令行 | engine-excel | 完成（tag `v0.2.0`） |
| v0.2.1 | 改钉 engine-core `v0.5.0`（统一钉最新版本，总仓库 `decisions/0017`） | engine-excel | 完成（tag `v0.2.1`） |
| v0.3.0 | **改与建**：改单元格（样式原样）；增删行（别的表里的公式、合并格、条件格式跟着移）；新建表；CSV 也能改格子、增删行（站主 2026-11-28 定）；写出前用 calamine 独立核对；借本机 Excel 的重算验收 | engine-excel | 大纲 |
| v0.4.0 | 增删列、增删改名工作表、格式（数字格式、加粗、颜色、列宽）（原 v0.6） | engine-excel | 大纲 |
| v0.5.0 | 图表（读出用的数据、新建简单的图）、透视表和表格对象里的数据（原 v0.7）。做完引擎的功能就齐了 | engine-excel | 大纲 |
| v0.6.0 | **接 Pomelo**（原 v0.4）：`youzi/excel.rs`（读、改、建）、`youzi/office.rs` 的读表和大表查询换成引擎 | Pomelo 为主，引擎只补接口、修 Bug | 大纲 |
| v0.7.0 | **接 Pith**（原 v0.5）：`research/content.rs` 的读表和 CSV 换成引擎 | Pith 为主，引擎只补接口、修 Bug | 大纲 |
| v1.0.0 | 完成体：接口和工具清单审一遍，Pomelo、Pith 一起改钉 `v1.0.0`，全量回归 | 全部 | 大纲 |

每一版都是「新增功能」：分 Phase，只在最后一个 Phase 收尾时打 tag。App 那边每次接入是它自己的一个版本，程度到时问站主。同一个 App 一次只接一个引擎（engine-pdf、engine-web、engine-word 也在接 Pith、Pomelo），撞上了就并进 App 的同一个版本。

## v0.2.0 读与查（计划）

Codex 照下表一个 Phase 一个 Phase 做，每个 Phase 做完写 `HANDOFF.md`，本机 Claude 审过再进下一个（Phase 1、2 是站主让本机 Claude 直接做的）。Phase 1–3 不依赖 engine-core；Phase 4 起依赖它（v0.3.0 的 `encoding`），Phase 5 钉 v0.4.1。

| Phase | 做什么 | 做完的样子 |
| --- | --- | --- |
| 1 骨架、样本与对照（完成） | 依赖（`zip`、`quick-xml`、`calamine`、`encoding_rs`、`chardetng`、`serde`、`serde_json`，登记 `THIRD_PARTY.md`）；`samples` feature：搬 Pomelo 的 `sample_xlsx`、Pith 的 `platform_xlsx`，再拼设计稿 §9 列的那些；`examples/make_samples` 写出到 `samples/out/`；借本机 Excel 把生成的样本另存成 .xls、.xlsb、.ods，加一份 Excel 自己存的 .xlsx，提交进 `samples/fixed/`，来源写进 `samples/README.md`。**搬之前**先把旧代码（Pomelo `excel.rs` 的读、`office.rs` 的表格部分，Pith `content.rs` 的表格和 CSV）原样复制进 `tests/baseline/`，只补最少的垫片，在样本和真实副本上跑一遍存成对照（样本的进 `tests/fixtures/baseline/`，真实副本的只放 `local/baseline/`）；真实文件批量核对的骨架（`#[ignore]`，`ENGINE_EXCEL_REAL` 指向 `local/`） | 样本能生成；固定样本提交了；对照存好；`check.sh` 两种配置都过 |
| 2 读 .xlsx（完成） | `Book::open`（按内容认格式；不是表格、损坏、加了密码、太大分开报；每个部件解压后的上限）；共享字符串（富文本、注音）、样式、日期（1900 / 1904、1900 年的闰年错）、百分比、数字的浮点误差、公式（共享公式平移、数组公式、`_xlfn.`）和「结果待 Excel 重算」；隐藏、保护、合并、不能改的地方、图表页；`outline`；表头的猜法；`Error` 枚举（中文 `Display`）；用 calamine 逐格独立核对 | `outline` 和带地址的读法和 Pomelo 的对照逐字段一样；每份样本每一格和 calamine 读出的值一致；真实副本也跑一遍 |
| 3 读与查（完成） | `read` 的 `cells`、`table` 两种视图；`rows`、`columns`、`where`（设计稿 §5）；`limit`、`max_chars`、`next`；`grid`、`text`（Pith 原来的样子）；`Cancel` 逐行检查；用 10 万行的样本量时间和内存，定要不要流式读（写成决定；站主定流式读，`docs/decisions/0003`） | Pomelo `read_rows`、`table_query` 和 Pith `sheet_text` 的对照一样（行号、日期的差别写进 `DIFF.md`）；10 万行的数字记进 `HANDOFF.md` |
| 4 CSV 和旧格式（完成） | CSV 的编码：engine-txt 的那套编码识别搬进 engine-core（feature `encoding`，engine-core 升 v0.3.0、打 tag；站主 2026-11-28 定），本引擎从这一期起依赖 engine-core，engine-txt 在它自己的版本里换过去（站主同意这次一起改）；分隔符照 Pith `csv_rows`；.xls、.xlsb、.ods 经 calamine；Excel 2003 的 XML 表格自己读、HTML 冒充的 .xls 报「这是网页」（站主定）；Numbers 借本机的 Numbers 导出 .xlsx 再读（站主已装，写成决定），非 Mac 交 `Unsupported` | 每种编码的 CSV 样本解对，GBK、Big5 不乱码；Pith `csv_rows`、Pomelo `parse_csv` 的测试照样过；固定样本读出的值和它们的 .xlsx 原件一样；`cargo check --target aarch64-unknown-linux-gnu --all-targets` 过 |
| 5 工具包和 find（完成） | 钉 engine-core 的 tag（v0.4.1，已推）；`tools/excel_outline.json`、`excel_read.json`、`excel_find.json`（说明、参数、出错、例子）；`Toolkit` 实现；`src/bin/engine-excel.rs` 命令行；`excel_find`（设计稿 §4 的位置）；`where` 的文字比较换成 engine-core 的归一化；`docs/toolkit.md` 定稿。按词找的单元是一行（站主定，`docs/decisions/0005`） | 清单过 engine-core 的自检；命令行 `tools`、`describe`、`call` 跑通；find 在样本上整句、按词、简繁、全角、按显示的日期、公式里、隐藏的表里都命中，位置和表头对 |
| 6 收尾（完成） | README、`CHANGELOG.md`、`HANDOFF.md`；真实副本批量核对一遍（读、查、找） | `./scripts/check.sh` 过；打 tag `v0.2.0` |

## 之后的版本（大纲，开工前细化成 Phase 表、站主看过再做）

- **v0.3.0 改与建**：搬 Pomelo 的 `plan_cell`、`plan_add`、`plan_delete`、`ranges_ending_at`、`apply`、`new_xlsx`、`clean_sheets` 和 14 个测试；`verify::compare`；`excel_edit`、`excel_create`；借 Excel 的重算验收（Mac，`#[ignore]`）。CSV 顺带能改格子、增删行，原来的编码、分隔符、换行、引号写法照旧（站主 2026-11-28 定，`docs/decisions/0005`）。核对：同样的改动，新文件和旧 `apply` 逐字节一样。
- **v0.4.0**：`excel_edit` 加增删列；`excel_sheet`、`excel_format`。
- **v0.5.0**：`excel_chart`；表格对象、透视表的数据由 `excel_outline` 列出、`excel_read` 读；有表格对象的表能增删行（跟着移表格对象的范围）。
- **v0.6.0 接 Pomelo**（在 Pomelo 仓库，照 Pomelo 的规矩）：`pomelo_excel`、`pomelo_table` 换成引擎的工具（Pomelo 照名字覆盖说明，`excel_edit` 默认只核对、进确认卡片）；知识库读表换成 `grid`；确认卡片、能改哪些文件、分段留在 Pomelo。引擎只补接口、修 Bug。
- **v0.7.0 接 Pith**（在 Pith 仓库）：下载到的 .xlsx、.xls、CSV 取正文换成 `Book::text`；Pith 只读表。引擎同上。
- **v1.0.0**：接口和工具清单审一遍；Pomelo、Pith 一起改钉 `v1.0.0` 回归。

## 用户验收清单

要站主亲自看、亲自做的，不挡开发：

- [ ] v0.2.0：在终端里用 `engine-excel call excel_read` 读一份自己的 Excel 副本，值、日期、百分比、公式读起来对；`engine-excel call excel_find` 找一个词（试一次「行名 数值」这种两个词的），位置和表头对；读一份 GBK 的 CSV 不乱码；读一份自己的 .numbers（会借 Numbers 导出，第一次要允许控制 Numbers）。命令怎么写见 `docs/toolkit.md`「命令行」。
- [ ] v0.3.0：改过、新建的文件在 Excel 里打开不弹「修复」；公式重算后的结果对；加的行样子跟上面一行一样。
- [ ] v0.4.0：在 Excel 里看格式、列宽、新加的表和列。
- [ ] v0.5.0：在 Excel 里看新建的图。
- [ ] v0.6.0：柚子读、提议、写入 Excel 照常；大表按行号、按条件查得到。
- [ ] v0.7.0：Pith 研究里下载到的表格、CSV 取出的正文和以前一样（日期变成看得懂的样子）。
