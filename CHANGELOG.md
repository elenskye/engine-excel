# CHANGELOG

每个发出去的版本（tag `v<版本>`）：公共接口和工具清单的变化、App 升级要改什么。

## v0.2.2（2026-12-01）

- 改钉 engine-core `v0.5.1`（统一钉最新版本，总仓库 `decisions/0017`）：`excel_find` 的查询开头、结尾是紧挨字母的横线时（「-MM」「self-」）也找得到，范围连横线交回（engine-word v0.4.0 收尾时发现，站主定当轮修、全部改钉）。别的接口和行为不变。
- **App 升级要改的**：改钉 `v0.2.2`，什么都不用改。

## v0.2.1

- 改钉 engine-core `v0.5.0`（统一钉最新版本，总仓库 `decisions/0017`）。engine-core 只加了 `stable_id`，本引擎没用到，接口和行为不变；App 升级什么都不用改。

## v0.2.0

首个可接入的版本：读与查、找、工具包和命令行。设计见 `docs/design.md`，接线见 `docs/toolkit.md`，选型见 `docs/decisions/0002`–`0005`。

### 公共接口

- **打开**：`Book::open(&bytes, &Open { name, encoding, limits: Limits { max_file, max_part }, cancel })`，按内容认格式（`Format`：xlsx、xlsm、xls、xlsb、ods、csv、numbers、xml2003）；`Book.sheets`（`SheetInfo { name, kind, visibility }`）、`date1904`、`recalc`、`csv`（`CsvInfo { encoding, delimiter, newline }`）；`names()`、`index(表名)`；`sniff`。
- **概况**：`outline()` → `Outline { format, recalc, csv, sheets: Vec<SheetOutline> }`，`.text()` 给模型。
- **读与查**：`read(&Read { sheet, rows, columns, filter, view, limit, max_chars, header_row })` → `Rows`（`Cond { column, op: Op, value }`，`View::{Cells, Table}`；默认 200 行 / 20000 字，上限 1000 / 100000）；`grid()` / `grid_at()` → `Grid`（`markdown_header`、`markdown_row`）；`text()`；`sheet()` / `sheet_at()` → `Sheet`（`Row { row, hidden, cells }`、`Row::line()`）。
- **找**：`find(&Query, &FindScope { sheets, range, within, header_row })` → `Found<ExcelLoc>`；`ExcelLoc { sheet, cell, row, col, header, row_label, within: Part, hidden: Option<Hidden>, label }`，`Within::{Values, Formulas, Both}`。再导出 engine-core 的 `Query`、`Found`、`Hit`、`Match`、`Source`。
- **值**：`Value::{Empty, Text, Number, Date { serial, time_only }, Percent, Bool, Error}`、`Cell { col, value, formula, stale }`（`display()`、`text()`）；`date_text`、`number_text`、`parse_date`、`OFFSET_1904`；`addr`（`Area`、`col_name`、`cell_name`、`parse_cell`）。
- **核对**：`verify::against_calamine(&bytes, &book)` → `Vec<Problem>`。
- **Numbers**：`numbers::installed()`；.numbers 由 `Book::open` 借本机 Numbers 导出（macOS），别的系统 `Unsupported`。
- **错误**：`Error`（`kind()` 是种类名，`Display` 是一句中文）：`not_spreadsheet`、`damaged`、`locked`、`too_large`、`no_sheet`、`bad_address`、`no_column`、`bad_condition`、`unknown_encoding`、`bad_args`（编码名写错）、`web_page`、`numbers_missing`、`numbers_failed`、`unsupported`、`cancelled`。
- **取消**：`Cancel`、`Cancelled` 是 engine-core 的。
- **工具包**：`tools::toolkit()`（`Toolkit<Limits>`）、`toolkit_with(limits)`、`manifest()`、`call()`；清单 `tools/excel_outline.json`、`excel_read.json`、`excel_find.json`（都是本机、不问、只读）。命令行 `engine-excel tools | describe | call`。
- 依赖 engine-core `v0.4.1`（feature `encoding`）、`calamine`、`zip`、`quick-xml`、`encoding_rs`、`memchr`、`serde`（`THIRD_PARTY.md`）。

### App 接入要做的

- 钉 `engine-excel = { git = "https://github.com/elenskye/engine-excel", tag = "v0.2.0" }`，engine-core 跟着钉 `v0.4.1`。
- 工具包：`engine_excel::tools::toolkit().with_overrides(&覆盖)?`，`Ctx.files` 交文件字节、`Ctx.cancel` 能取消；改说明的口吻、调 `limit`、`max_hits` 照 `docs/toolkit.md`。
- 行号是文件里的物理行号（表头也占号）。Pomelo 的 `pomelo_table` 原来按数据行从 1 数，接入时提示词和测试跟着改（设计稿 §8）。
- 改文件的工具在 v0.3，这一版还没有。

## v0.1.0（未打 tag）

- 初始化仓库：`CLAUDE.md`（引擎开发准则 + 本引擎的约定）、设计稿 `docs/design.md`、范围 `docs/decisions/0001`、接线说明草案 `docs/toolkit.md`、版本表和 v0.2.0 的 Phase 计划。
- 还没有可用的接口（只有 `VERSION`），App 不要引用这一版。
