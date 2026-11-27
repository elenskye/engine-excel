# 工具包接线说明（草案）

> v0.1.0 草案，v0.2.0 Phase 5 定稿。工具清单在 `tools/`，格式见 engine-core 的设计稿；每个工具做什么见 `docs/design.md` §1。

## App 要交什么

engine-excel 的工具都在本机跑、不花钱，`Ctx` 里用到的只有：

| `Ctx` | 用来 |
| --- | --- |
| `files` | 读 `file` 参数指的文件；App 在这里管能读哪些路径。Numbers 要 `local_path`（借 Numbers 导出） |
| `cancel` | 大表的读、查、找、改逐行检查 |
| `progress` | 大表、批量读时报进度 |
| `keys`、`approve`、`prices` | 不用（没有花钱的工具） |

建 `Toolkit` 时交一次：文件大小上限（默认 50 MB）、每个部件解压后的上限（默认 500 MB）。

改文件的工具（`excel_edit`、`excel_create`、`excel_sheet`、`excel_format`、`excel_chart` 新建图）把新文件的字节放在 `Output.attachments`，带建议的文件名。**引擎从不改原文件**，写回原处还是另存由 App 定。

## App 能覆盖什么

按工具名覆盖：说明、默认值、上限（只能收紧）、确认方式、关掉。常见的：

- 先给用户看再写：`excel_edit` 的 `check_only` 默认值改成 `true`。模型提议的改动进 App 的确认卡片（`data` 里每处有前后对照和能序列化的 `op`），用户勾选后，App 把勾上的 `op` 交给 Rust 的 `edit::apply`，拿新文件的字节写入。写入前用 `data` 里原文件的 SHA-256 核对文件没被别处改过。
- 只给模型读，不给改：关掉 `excel_edit`、`excel_create` 等改文件的工具。
- 调读的默认行数：`excel_read` 的 `limit`、`max_chars`。
- 说明的口吻：Pomelo 的柚子、Pith 的研究 Agent 各写各的说明。

## 两家怎么接

| App | 接哪些 | 替换掉的 |
| --- | --- | --- |
| Pomelo（v0.4） | 柚子：`excel_outline`、`excel_read`、`excel_find`、`excel_edit`（只核对，进卡片）、`excel_create`；卡片写入：`edit::apply`；知识库读表：`Book::grid` | `youzi/excel.rs`、`youzi/office.rs` 的表格部分；`pomelo_excel`、`pomelo_table` 两个工具（「能改哪些文件」留在 Pomelo） |
| Pith（v0.5） | 下载到的表格取正文：`Book::text` | `research/content.rs` 的 `sheet_text`、`csv_rows` 和 CSV 的解码 |
| Peck | 先不接（后期） | — |

## 给模型的结果怎么读

- 带地址的读法：每行「行号：列=值 | 列=值」，公式写成「=B3*2（结果 6000）」，没重算的写「（结果待 Excel 重算）」。
- 行号是文件里的行号（表头也占号），读、查、找、改都用这一套。改的时候行号照改之前读到的写，不用替前面的改动重新算。
- 太长读不完时，结果里有 `next`，照它接着读。
