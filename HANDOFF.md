# HANDOFF

更新：2026-11-27 · v0.1.0 计划 · 本机 Claude

## 现在在哪

v0.1.0 只有计划和骨架，没有可用的接口。下一步 v0.2.0「读与查」，Phase 计划在 `ROADMAP.md`，**等站主看过再开工**。

这一轮写了：

- `CLAUDE.md`：开头的「是什么」；「一」到「五」由总仓库的 `scripts/compose-claude.py` 从 `GUIDE.md` 照抄进来；「六」是本引擎的依赖、Mac 专属、位置约定、改文件、边界、检查、文档表。
- `docs/design.md`：
  - 现状（Pomelo、Pith 各有什么、出处和行数）；
  - 工具清单草案（8 个工具，各在哪一版做）和错误种类；
  - Rust 接口；
  - 读法（每种格子写给模型的样子、要留意的坑）；
  - 位置和 find；
  - 大表按需查；
  - CSV 和旧格式；
  - 改与建；
  - 迁移和核对；
  - 样本和真实文件；
  - Mac 专属；
  - 还没定的。
- `docs/decisions/0001-scope-and-roles.md`（站主定的范围、边界、接入顺序、分工，自足的一份）、`docs/toolkit.md`（接线说明草案）。
- `ROADMAP.md`（版本表到 1.0、v0.2.0 的 6 个 Phase、用户验收清单）、`README.md`、`CHANGELOG.md`、`THIRD_PARTY.md`（计划中的依赖）。
- 骨架：`Cargo.toml`（还没加依赖）、`src/lib.rs`（`VERSION` 和版本测试）、`scripts/check.sh`、`.gitignore`、`.claude/settings.json`、`AGENTS.md` → `CLAUDE.md`。

## 测试

- `./scripts/check.sh`：通过（`cargo fmt --check`、`cargo test` 1 个、`cargo clippy --all-targets -D warnings`）。

## 已知问题、要留意的

- 行号一律用文件里的物理行号（表头也占号）。Pomelo `pomelo_table` 原来按数据行从 1 数、不算表头，接 Pomelo 时提示词和测试跟着改（设计稿 §8）。
- 表头的猜法、按词找的单元（一格还是一行）是 Claude 定的草案，Phase 2、Phase 5 用真实表格再校（设计稿 §4、§11）。
- Phase 1 要借本机的 Excel 把样本另存成 .xls、.xlsb、.ods。第一次控制 Excel 时 macOS 会弹「允许控制」，要站主点允许。
- 旧代码的对照工具把 Pomelo、Pith 的几段代码原样复制进 `tests/baseline/`，只在测试里用，不进库。两个 App 仓库只读。
- CSV 的编码识别和 engine-txt 是同一套规则，共用一份还是各写一份，Phase 4 前和 engine-txt 一起定。

## 等你

1. **GitHub**：建 `elenskye/engine-excel`，照总仓库会话给的命令加远端、push。
2. **真实表格副本**：v0.2 要拿真实文件核对读、查、找（v0.3 起还有改）。从你自己的文件夹（文稿、下载这类）复制副本，**不要从 Pomelo 的知识库或各 App 的正式数据目录里拿**。先建目录：

   ```bash
   mkdir -p ~/Documents/GitHub/personal-engine-studio/engine-excel/local/xlsx ~/Documents/GitHub/personal-engine-studio/engine-excel/local/csv ~/Documents/GitHub/personal-engine-studio/engine-excel/local/old
   ```

   然后在访达里把副本拖进去（按住 Option 拖是复制）：
   - `local/xlsx/`：
     - Excel 存过的、你常用的几份（预算、记账、成绩、课表这类），最好有公式（含跨表的）、日期、百分比、合并的标题、好几张表；
     - 带图表、套用表格格式、批注、数据透视表、条件格式的各一份更好；
     - 一份大表（几万行以上）；
     - WPS 存的一两份；
     - 加了打开密码的一份，只用来测「打不开」。
   - `local/csv/`：政府、统计网站下载的（常是 GBK）、Excel 导出的、别的系统导出的（制表符、分号隔开）各一两份。
   - `local/old/`：.xls、.ods、.numbers 各一两份。

   这些文件只在本机，`.gitignore` 不收 `local/`。
3. **Numbers**（不急，Phase 4 用）：这台 Mac 没装 Numbers。要能读 .numbers，就在 App Store 装 Numbers（免费），引擎借它导出；不装，引擎就说明读不了、请你在 Numbers 里导出。
4. **CSV 要不要能改**（不急，v0.3 开工前定）：问卷的范围里只写了「CSV」。推荐 v0.3 顺带做：改格子、增删行，原来的编码、分隔符、换行照旧。
5. **看 v0.2.0 的计划**：`ROADMAP.md`「v0.2.0 读与查」。

## 下一轮

站主批了计划之后，让 Codex 做 v0.2.0 Phase 1：

> 读 AGENTS.md、HANDOFF.md、ROADMAP.md「v0.2.0」、docs/design.md §0、§3、§8、§9；做 Phase 1（依赖、samples feature 和生成的样本、借本机 Excel 转的固定样本、先用旧代码存好对照、真实文件核对骨架）。Pomelo、Pith 仓库只读。做完写 HANDOFF。

Codex 做完回到本机 Claude 审核、commit。Phase 5 要等 engine-core 发 v0.2.0 的 tag。
