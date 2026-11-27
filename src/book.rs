//! 读进来的工作簿：每张表的行和格子、不能改的地方、表头的猜法、概况（`outline`）。

use crate::addr::{Area, col_name};
use crate::cancel::Cancel;
use crate::error::{Error, Result};
use crate::sniff::{Format, sniff};
use crate::value::Cell;
use serde::Serialize;

/// 打开的选项。
#[derive(Debug, Clone, Copy)]
pub struct Open<'a> {
    /// 文件名（认 CSV、给 CSV 的表起名用；不读这个路径）。
    pub name: &'a str,
    /// CSV 的编码（`gbk`、`big5`…），不给就猜。
    pub encoding: Option<&'a str>,
    pub limits: Limits,
    pub cancel: Option<&'a Cancel>,
}

impl<'a> Open<'a> {
    pub fn new(name: &'a str) -> Open<'a> {
        Open {
            name,
            encoding: None,
            limits: Limits::default(),
            cancel: None,
        }
    }
}

/// 上限：文件大小，和每个部件解压后的大小（防压缩炸弹）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub max_file: u64,
    pub max_part: u64,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            max_file: 50 * 1024 * 1024,
            max_part: 500 * 1024 * 1024,
        }
    }
}

/// 表的种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SheetKind {
    Worksheet,
    /// 图表页：没有格子。
    Chart,
    /// 宏表（Excel 4 的 XLM）。
    Macro,
    /// 对话框表（Excel 5）。
    Dialog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Visible,
    Hidden,
    /// 只能在 VBA 里取消隐藏的。
    VeryHidden,
}

/// 表里有它，就只能改格子、不能增删行（设计稿 §3、§7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fixed {
    Drawing,
    Comments,
    Table,
    Pivot,
    Extension,
}

impl Fixed {
    pub fn label(self) -> &'static str {
        match self {
            Fixed::Drawing => "图表或图片",
            Fixed::Comments => "批注",
            Fixed::Table => "表格对象",
            Fixed::Pivot => "数据透视表",
            Fixed::Extension => "扩展的条件格式等扩展内容",
        }
    }
}

/// 一行：物理行号（从 1 起）、是不是隐藏的、有内容的格子（按列排好）。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub row: u32,
    pub hidden: bool,
    pub cells: Vec<Cell>,
}

impl Row {
    pub fn cell(&self, col: u32) -> Option<&Cell> {
        self.cells
            .binary_search_by_key(&col, |c| c.col)
            .ok()
            .map(|i| &self.cells[i])
    }
}

/// 一张表。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sheet {
    pub name: String,
    pub kind: SheetKind,
    pub visibility: Visibility,
    pub protected: bool,
    /// 有内容的行，按行号排好。
    pub rows: Vec<Row>,
    pub merged: Vec<Area>,
    /// 数组公式占的范围。
    pub arrays: Vec<Area>,
    /// 隐藏的列：(第一列, 最后一列)。
    pub hidden_cols: Vec<(u32, u32)>,
    pub fixed: Vec<Fixed>,
}

/// 表头猜的时候看前几行有内容的。
const HEADER_LOOK: usize = 10;

impl Sheet {
    pub fn row(&self, row: u32) -> Option<&Row> {
        self.rows
            .binary_search_by_key(&row, |r| r.row)
            .ok()
            .map(|i| &self.rows[i])
    }

    pub fn cell(&self, col: u32, row: u32) -> Option<&Cell> {
        self.row(row)?.cell(col)
    }

    /// 最后一行有内容的行号（空表是 0）。
    pub fn last_row(&self) -> u32 {
        self.rows.last().map_or(0, |r| r.row)
    }

    /// 最右一列有内容的列号（空表是 0）。
    pub fn last_col(&self) -> u32 {
        self.rows
            .iter()
            .filter_map(|r| r.cells.last().map(|c| c.col))
            .max()
            .unwrap_or(0)
    }

    pub fn col_hidden(&self, col: u32) -> bool {
        self.hidden_cols
            .iter()
            .any(|(a, b)| (*a..=*b).contains(&col))
    }

    /// 合并在别的格子里（不是左上角那格）时，交回它所在的合并范围。
    pub fn merged_into(&self, col: u32, row: u32) -> Option<Area> {
        self.merged
            .iter()
            .copied()
            .find(|m| m.contains(col, row) && (m.first_col, m.first_row) != (col, row))
    }

    /// 猜表头行：前 10 行有内容的里，跳过只有一格的标题行，取第一行大半是文字的。只有一列的表，第一行是文字就是它。
    pub fn header_row(&self) -> Option<u32> {
        let one_col = self.last_col() <= 1;
        for r in self.rows.iter().take(HEADER_LOOK) {
            let filled: Vec<&Cell> = r.cells.iter().filter(|c| !c.is_blank()).collect();
            if filled.is_empty() {
                continue;
            }
            let text = filled
                .iter()
                .filter(|c| c.formula.is_none() && c.value.is_text())
                .count();
            if one_col {
                return (text == 1).then_some(r.row);
            }
            if filled.len() < 2 {
                continue;
            }
            if text * 2 > filled.len() {
                return Some(r.row);
            }
        }
        None
    }

    /// 表头行里每列的字：(列号, 列名)。
    pub fn header(&self, header_row: u32) -> Vec<(u32, String)> {
        self.row(header_row).map_or(vec![], |r| {
            r.cells
                .iter()
                .map(|c| (c.col, name(&c.display())))
                .filter(|(_, t)| !t.is_empty())
                .collect()
        })
    }

    /// 这一行的行名：最左边的文字格。
    pub fn row_label(&self, row: &Row) -> Option<String> {
        row.cells
            .iter()
            .find(|c| c.formula.is_none() && c.value.is_text())
            .map(|c| name(&c.display()))
    }

    /// `cells` 视图的一行：`3：A=房租 | B=3000`，空格子不写、格子里的换行换成空格，隐藏的行标出来。
    pub fn line(&self, row: &Row) -> String {
        let cells: Vec<String> = row
            .cells
            .iter()
            .filter(|c| !c.is_blank())
            .map(|c| format!("{}={}", col_name(c.col), flat(&c.text())))
            .collect();
        format!(
            "{}{}：{}",
            row.row,
            if row.hidden { "（隐藏的行）" } else { "" },
            cells.join(" | ")
        )
    }

    /// 有内容的行数。
    pub fn rows_with_content(&self) -> usize {
        self.rows
            .iter()
            .filter(|r| r.cells.iter().any(|c| !c.is_blank()))
            .count()
    }
}

/// 列名、行名：去掉前后空白，中间连着的空白（含换行）并成一个空格。
fn name(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 换行、制表符换成空格。
fn flat(s: &str) -> String {
    s.replace("\r\n", " ").replace(['\n', '\r', '\t'], " ")
}

/// 一份表格。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Book {
    pub format: Format,
    pub sheets: Vec<Sheet>,
    /// 日期从 1904 年算（值已经换算成 1900 年起算的序号）。
    pub date1904: bool,
    /// 整份要 Excel 打开时全量重算：公式的结果都待重算。
    pub recalc: bool,
}

impl Book {
    /// 按内容认格式，读进来。
    pub fn open(bytes: &[u8], open: &Open) -> Result<Book> {
        if bytes.len() as u64 > open.limits.max_file {
            return Err(Error::TooLarge {
                limit_mb: open.limits.max_file / (1024 * 1024),
            });
        }
        match sniff(bytes, open.name)? {
            f @ (Format::Xlsx | Format::Xlsm) => crate::xlsx::read(bytes, open, f),
            Format::Xls | Format::Xlsb | Format::Ods => Err(Error::Unsupported {
                what: "读 .xls、.xlsb、.ods（v0.2 Phase 4）",
            }),
            Format::Csv => Err(Error::Unsupported {
                what: "读 CSV（v0.2 Phase 4）",
            }),
            Format::Numbers => Err(Error::Unsupported {
                what: "读 Numbers 文件（v0.2 Phase 4）",
            }),
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.sheets.iter().map(|s| s.name.clone()).collect()
    }

    /// 按表名找：先精确、再不分大小写；只有一张表时可以不写。
    pub fn sheet(&self, name: &str) -> Result<&Sheet> {
        let want = name.trim();
        let found = if want.is_empty() {
            (self.sheets.len() == 1).then(|| &self.sheets[0])
        } else {
            self.sheets.iter().find(|s| s.name == want).or_else(|| {
                self.sheets
                    .iter()
                    .find(|s| s.name.to_lowercase() == want.to_lowercase())
            })
        };
        found.ok_or_else(|| Error::NoSheet {
            name: want.to_string(),
            have: self.names(),
        })
    }

    /// 概况：每张表的大小、表头、合并、不能改的地方。
    pub fn outline(&self) -> Outline {
        let sheets = self
            .sheets
            .iter()
            .map(|s| {
                let header_row = s.header_row();
                SheetOutline {
                    name: s.name.clone(),
                    kind: s.kind,
                    visibility: s.visibility,
                    protected: s.protected,
                    rows: s.rows_with_content(),
                    last_row: s.last_row(),
                    last_col: s.last_col(),
                    hidden_rows: s.rows.iter().filter(|r| r.hidden).count(),
                    hidden_cols: s.hidden_cols.clone(),
                    merged: s.merged.clone(),
                    arrays: s.arrays.clone(),
                    header_row,
                    header: header_row.map_or(vec![], |r| s.header(r)),
                    fixed: s.fixed.clone(),
                }
            })
            .collect();
        Outline {
            format: self.format,
            recalc: self.recalc,
            sheets,
        }
    }
}

/// `excel_outline` 的结果。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Outline {
    pub format: Format,
    pub recalc: bool,
    pub sheets: Vec<SheetOutline>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SheetOutline {
    pub name: String,
    pub kind: SheetKind,
    pub visibility: Visibility,
    pub protected: bool,
    /// 有内容的行数。
    pub rows: usize,
    /// 用到第几行、第几列（有内容的；空表是 0）。
    pub last_row: u32,
    pub last_col: u32,
    pub hidden_rows: usize,
    pub hidden_cols: Vec<(u32, u32)>,
    pub merged: Vec<Area>,
    pub arrays: Vec<Area>,
    /// 猜的表头行，和这一行每列的字。
    pub header_row: Option<u32>,
    pub header: Vec<(u32, String)>,
    pub fixed: Vec<Fixed>,
}

impl Outline {
    /// 写给模型的样子，一张表一段。
    pub fn text(&self) -> String {
        let mut out = format!("{}，{} 张表。", self.format.label(), self.sheets.len());
        if self.recalc {
            out.push_str("整份要 Excel 打开时重算，公式的结果都待 Excel 重算。");
        }
        for s in &self.sheets {
            out.push('\n');
            out.push_str(&s.text());
        }
        out
    }
}

impl SheetOutline {
    pub fn text(&self) -> String {
        let mut notes = vec![];
        match self.visibility {
            Visibility::Visible => {}
            Visibility::Hidden => notes.push("隐藏的表".to_string()),
            Visibility::VeryHidden => notes.push("很隐藏的表，只能在 VBA 里取消隐藏".to_string()),
        }
        if self.protected {
            notes.push("设了保护，不能改".into());
        }
        if !self.fixed.is_empty() {
            notes.push(format!(
                "有{}，只能改格子、不能加行删行",
                self.fixed
                    .iter()
                    .map(|f| f.label())
                    .collect::<Vec<_>>()
                    .join("、")
            ));
        }
        let mut notes = if notes.is_empty() {
            String::new()
        } else {
            format!("（{}）", notes.join("，"))
        };
        match self.kind {
            SheetKind::Chart => return format!("- 「{}」图表页，没有格子{notes}", self.name),
            SheetKind::Macro => notes.insert_str(0, "（宏表）"),
            SheetKind::Dialog => notes.insert_str(0, "（对话框表）"),
            SheetKind::Worksheet => {}
        }
        if self.last_row == 0 {
            return format!("- 「{}」空的{notes}", self.name);
        }
        let mut line = format!(
            "- 「{}」{} 行，到第 {} 行、{} 列{notes}",
            self.name,
            self.rows,
            self.last_row,
            col_name(self.last_col)
        );
        match self.header_row {
            Some(r) => line.push_str(&format!(
                "；表头第 {r} 行：{}",
                self.header
                    .iter()
                    .map(|(c, t)| format!("{} {t}", col_name(*c)))
                    .collect::<Vec<_>>()
                    .join(" · ")
            )),
            None => line.push_str("；猜不出表头"),
        }
        if !self.merged.is_empty() {
            line.push_str(&format!(
                "；合并的格子 {}（只改左上角那格）",
                self.merged
                    .iter()
                    .map(Area::to_string)
                    .collect::<Vec<_>>()
                    .join("、")
            ));
        }
        if !self.arrays.is_empty() {
            line.push_str(&format!(
                "；数组公式 {}（不能改）",
                self.arrays
                    .iter()
                    .map(Area::to_string)
                    .collect::<Vec<_>>()
                    .join("、")
            ));
        }
        if self.hidden_rows > 0 {
            line.push_str(&format!("；隐藏的行 {} 行", self.hidden_rows));
        }
        if !self.hidden_cols.is_empty() {
            let cols: Vec<String> = self
                .hidden_cols
                .iter()
                .filter(|(a, _)| *a <= self.last_col.max(1))
                .map(|(a, b)| {
                    if a == b {
                        col_name(*a)
                    } else {
                        format!(
                            "{}:{}",
                            col_name(*a),
                            col_name((*b).min(self.last_col.max(*a)))
                        )
                    }
                })
                .collect();
            if !cols.is_empty() {
                line.push_str(&format!("；隐藏的列 {}", cols.join("、")));
            }
        }
        line
    }
}
