//! 读 .xlsx / .xlsm（只用 zip + quick-xml，照 Pomelo `youzi/excel.rs` 的读法）。
//!
//! 和 Pomelo 不同的：工作簿、共享字符串、样式按关系找（不写死路径）；图表页、宏表认得出；共享公式先记下主格，
//! 不用每格回头找；`t="d"` 的 ISO 日期、`_x000D_` 这类转义、1900 年的闰年错照 Excel 显示；只读，不留原 XML
//! （v0.3 改文件时另走一套保原样的读法）。

use crate::addr::{Area, parse_cell};
use crate::book::{Book, Fixed, Open, Row, Sheet, SheetKind, Visibility};
use crate::error::{Error, Result};
use crate::formula::{no_prefix, translate};
use crate::sniff::Format;
use crate::value::{Cell, NumKind, OFFSET_1904, Value, builtin_kind, code_kind, parse_date};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use std::collections::HashMap;
use std::io::{Cursor, Read};

// ---------- 包 ----------

struct Package<'a> {
    zip: zip::ZipArchive<Cursor<&'a [u8]>>,
    /// 小写的名字 → 包里的名字（有的程序写的关系和包里的名字大小写不一样）。
    lower: HashMap<String, String>,
    max_part: u64,
}

impl<'a> Package<'a> {
    fn new(bytes: &'a [u8], max_part: u64) -> Result<Package<'a>> {
        let zip = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|_| Error::Damaged { part: "压缩包" })?;
        let lower = zip
            .file_names()
            .flatten()
            .map(|n| (n.to_lowercase(), n.to_string()))
            .collect();
        Ok(Package {
            zip,
            lower,
            max_part,
        })
    }

    /// 一个部件的文字；没有这个部件交 `None`。
    fn text(&mut self, name: &str, part: &'static str) -> Result<Option<String>> {
        let name = name.trim_start_matches('/');
        let actual = if self.zip.index_for_name(name).is_some() {
            name.to_string()
        } else if let Some(n) = self.lower.get(&name.to_lowercase()) {
            n.clone()
        } else if let Some(n) = self.lower.get(&percent_decoded(name).to_lowercase()) {
            n.clone()
        } else {
            return Ok(None);
        };
        let f = self
            .zip
            .by_name(&actual)
            .map_err(|_| Error::Damaged { part })?;
        if f.size() > self.max_part {
            return Err(Error::TooLarge {
                limit_mb: self.max_part / (1024 * 1024),
            });
        }
        let mut bytes = Vec::with_capacity(f.size().min(64 * 1024 * 1024) as usize);
        f.take(self.max_part + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Damaged { part })?;
        if bytes.len() as u64 > self.max_part {
            return Err(Error::TooLarge {
                limit_mb: self.max_part / (1024 * 1024),
            });
        }
        Ok(Some(xml_text(bytes)))
    }
}

/// XML 的字节 → 文字：UTF-8（去掉 BOM），UTF-16 有 BOM 的照 BOM。
fn xml_text(bytes: Vec<u8>) -> String {
    if let Some((enc, bom)) = encoding_rs::Encoding::for_bom(&bytes) {
        return enc
            .decode_without_bom_handling(&bytes[bom..])
            .0
            .into_owned();
    }
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

fn percent_decoded(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && b[i + 1].is_ascii_hexdigit()
            && b[i + 2].is_ascii_hexdigit()
        {
            let hex = |x: u8| (x as char).to_digit(16).unwrap_or(0) as u8;
            out.push(hex(b[i + 1]) * 16 + hex(b[i + 2]));
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 部件所在的目录（带结尾的 `/`）。
fn dir_of(part: &str) -> &str {
    part.rfind('/').map_or("", |i| &part[..=i])
}

/// 关系里的 Target → 包里的路径（相对 `base` 目录；`/` 开头的从根算；`..` 往上）。
fn resolve(base: &str, target: &str) -> String {
    let joined = if let Some(abs) = target.strip_prefix('/') {
        abs.to_string()
    } else {
        format!("{base}{target}")
    };
    let mut parts: Vec<&str> = vec![];
    for p in joined.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

fn rels_of(part: &str) -> String {
    let (dir, file) = part.rsplit_once('/').unwrap_or(("", part));
    if dir.is_empty() {
        format!("_rels/{file}.rels")
    } else {
        format!("{dir}/_rels/{file}.rels")
    }
}

struct Rel {
    id: String,
    /// 类型 URL 的最后一段：`worksheet`、`sharedStrings`…
    kind: String,
    target: String,
    external: bool,
}

fn parse_rels(xml: &str, base: &str) -> Vec<Rel> {
    let mut out = vec![];
    let mut r = Reader::from_str(xml);
    loop {
        match r.read_event() {
            Ok(Event::Empty(e) | Event::Start(e)) if e.local_name().as_ref() == "Relationship" => {
                let (Some(id), Some(ty), Some(target)) =
                    (attr(&e, "Id"), attr(&e, "Type"), attr(&e, "Target"))
                else {
                    continue;
                };
                let external = attr(&e, "TargetMode").is_some_and(|m| m == "External");
                let kind = ty.rsplit('/').next().unwrap_or("").to_string();
                let target = if external {
                    target
                } else {
                    resolve(base, &target)
                };
                out.push(Rel {
                    id,
                    kind,
                    target,
                    external,
                });
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

/// 属性值（按本地名找，`r:id` 写 `id`），反转义过。
pub(crate) fn attr(e: &BytesStart, key: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| AsRef::<str>::as_ref(&a.key.local_name()) == key)
        .and_then(|a| {
            quick_xml::escape::unescape(&a.value)
                .ok()
                .map(|v| v.into_owned())
        })
}

/// 元素里的字：先照 XML 的规矩把原样的换行（`\r\n`、`\r`）统一成 `\n`，再反转义（`&#13;` 这样写的回车留着）。
/// Excel 会把格子里的换行原样写成 `\r\n`。
fn unesc(s: &str) -> String {
    let s = if s.contains('\r') {
        std::borrow::Cow::Owned(s.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(s)
    };
    quick_xml::escape::unescape(&s).map_or_else(|_| s.to_string(), |c| c.into_owned())
}

/// OOXML 字符串里的 `_xHHHH_`（一个 UTF-16 单元，如 `_x000D_` 是回车）换回字；`_x005F_` 是字面的下划线。
fn ooxml_unescape(s: &str) -> String {
    if !s.contains("_x") {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut units: Vec<u16> = vec![];
    let mut i = 0;
    let flush = |units: &mut Vec<u16>, out: &mut String| {
        if !units.is_empty() {
            out.push_str(&String::from_utf16_lossy(units));
            units.clear();
        }
    };
    while i < b.len() {
        if b[i] == b'_'
            && i + 7 <= b.len()
            && b[i + 1] == b'x'
            && b[i + 6] == b'_'
            && b[i + 2..i + 6].iter().all(u8::is_ascii_hexdigit)
        {
            let unit = u16::from_str_radix(&s[i + 2..i + 6], 16).unwrap_or(0xFFFD);
            units.push(unit);
            i += 7;
            continue;
        }
        flush(&mut units, &mut out);
        let ch = s[i..].chars().next().unwrap_or('\u{FFFD}');
        out.push(ch);
        i += ch.len_utf8().max(1);
    }
    flush(&mut units, &mut out);
    out
}

/// 一段字符串 XML 里 `<t>` 的字（富文本各段拼起来，注音 `rPh` 不算）。
fn t_text(xml: &str) -> String {
    let mut r = Reader::from_str(xml);
    let mut out = String::new();
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref() == "t" => {
                let end = e.to_end().into_owned();
                if let Ok(span) = r.read_to_end(end.name()) {
                    out.push_str(&unesc(&xml[span.start as usize..span.end as usize]));
                }
            }
            Ok(Event::Start(e)) if e.local_name().as_ref() == "rPh" => {
                let end = e.to_end().into_owned();
                let _ = r.read_to_end(end.name());
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    ooxml_unescape(&out)
}

// ---------- 共享字符串、样式 ----------

fn parse_strings(xml: &str) -> Result<Vec<String>> {
    let mut out = vec![];
    let mut r = Reader::from_str(xml);
    loop {
        match r.read_event() {
            Ok(Event::Start(e)) if e.local_name().as_ref() == "si" => {
                let end = e.to_end().into_owned();
                let span = r.read_to_end(end.name()).map_err(|_| Error::Damaged {
                    part: "共享字符串",
                })?;
                out.push(t_text(&xml[span.start as usize..span.end as usize]));
            }
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "si" => out.push(String::new()),
            Ok(Event::Eof) => break,
            Err(_) => {
                return Err(Error::Damaged {
                    part: "共享字符串"
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

/// 每种格子格式（`cellXfs` 里的第几个）是哪类数字格式。
#[derive(Default)]
struct Styles {
    kinds: Vec<NumKind>,
}

impl Styles {
    fn parse(xml: &str) -> Styles {
        let mut custom: HashMap<u32, String> = HashMap::new();
        let mut ids = vec![];
        let mut r = Reader::from_str(xml);
        // 只认 <numFmts> 里的：<dxfs>（条件格式、表格样式的差异格式）里也有 numFmt，可能把 14 号重定义成别的
        let (mut in_xfs, mut in_fmts) = (false, false);
        loop {
            match r.read_event() {
                Ok(Event::Start(e)) if e.local_name().as_ref() == "cellXfs" => in_xfs = true,
                Ok(Event::End(e)) if e.local_name().as_ref() == "cellXfs" => in_xfs = false,
                Ok(Event::Start(e)) if e.local_name().as_ref() == "numFmts" => in_fmts = true,
                Ok(Event::End(e)) if e.local_name().as_ref() == "numFmts" => in_fmts = false,
                Ok(Event::Empty(e) | Event::Start(e))
                    if in_fmts && e.local_name().as_ref() == "numFmt" =>
                {
                    if let (Some(id), Some(code)) = (
                        attr(&e, "numFmtId").and_then(|v| v.parse().ok()),
                        attr(&e, "formatCode"),
                    ) {
                        custom.insert(id, code);
                    }
                }
                Ok(Event::Empty(e) | Event::Start(e))
                    if in_xfs && e.local_name().as_ref() == "xf" =>
                {
                    ids.push(
                        attr(&e, "numFmtId")
                            .and_then(|v| v.parse::<u32>().ok())
                            .unwrap_or(0),
                    );
                }
                Ok(Event::Eof) | Err(_) => break,
                _ => {}
            }
        }
        let kinds = ids
            .iter()
            .map(|id| {
                custom
                    .get(id)
                    .map_or_else(|| builtin_kind(*id), |code| code_kind(code))
            })
            .collect();
        Styles { kinds }
    }

    fn kind(&self, s: u32) -> NumKind {
        self.kinds
            .get(s as usize)
            .copied()
            .unwrap_or(NumKind::Plain)
    }
}

// ---------- 工作簿 ----------

struct Entry {
    name: String,
    rid: String,
    visibility: Visibility,
}

pub(crate) fn read(bytes: &[u8], open: &Open, format: Format) -> Result<Book> {
    let mut pkg = Package::new(bytes, open.limits.max_part)?;
    let root = pkg.text("_rels/.rels", "包的关系")?.unwrap_or_default();
    let wb_path = parse_rels(&root, "")
        .into_iter()
        .find(|r| r.kind == "officeDocument")
        .map_or_else(|| "xl/workbook.xml".to_string(), |r| r.target);
    let workbook = pkg
        .text(&wb_path, "工作簿")?
        .ok_or(Error::Damaged { part: "工作簿" })?;
    let base = dir_of(&wb_path).to_string();
    let rels = parse_rels(
        &pkg.text(&rels_of(&wb_path), "工作簿的关系")?
            .unwrap_or_default(),
        &base,
    );

    let (mut entries, mut date1904, mut recalc) = (vec![], false, false);
    let mut r = Reader::from_str(&workbook);
    loop {
        match r.read_event() {
            Ok(Event::Empty(e) | Event::Start(e)) => match e.local_name().as_ref() {
                "workbookPr" => {
                    date1904 = matches!(attr(&e, "date1904").as_deref(), Some("1" | "true"))
                }
                "calcPr" => {
                    recalc = matches!(attr(&e, "fullCalcOnLoad").as_deref(), Some("1" | "true"))
                }
                "sheet" => {
                    if let (Some(name), Some(rid)) = (attr(&e, "name"), attr(&e, "id")) {
                        let visibility = match attr(&e, "state").as_deref() {
                            Some("hidden") => Visibility::Hidden,
                            Some("veryHidden") => Visibility::VeryHidden,
                            _ => Visibility::Visible,
                        };
                        entries.push(Entry {
                            name,
                            rid,
                            visibility,
                        });
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(_) => return Err(Error::Damaged { part: "工作簿" }),
            _ => {}
        }
    }
    if entries.is_empty() {
        return Err(Error::Damaged { part: "工作簿" });
    }
    let find = |kind: &str, default: &str| {
        rels.iter()
            .find(|r| r.kind == kind && !r.external)
            .map_or_else(|| format!("{base}{default}"), |r| r.target.clone())
    };
    let strings = match pkg.text(&find("sharedStrings", "sharedStrings.xml"), "共享字符串")? {
        Some(xml) => parse_strings(&xml)?,
        None => vec![],
    };
    let styles = pkg
        .text(&find("styles", "styles.xml"), "样式")?
        .map(|x| Styles::parse(&x))
        .unwrap_or_default();
    let ctx = Ctx {
        strings: &strings,
        styles: &styles,
        date1904,
        recalc,
        cancel: open.cancel,
    };

    let mut sheets = vec![];
    for e in entries {
        if let Some(c) = open.cancel {
            c.check()?;
        }
        let rel = rels.iter().find(|r| r.id == e.rid);
        let kind = match rel.map(|r| r.kind.as_str()) {
            Some("chartsheet") => SheetKind::Chart,
            Some("xlMacrosheet" | "macrosheet" | "xlIntlMacrosheet") => SheetKind::Macro,
            Some("dialogsheet") => SheetKind::Dialog,
            _ => SheetKind::Worksheet,
        };
        let empty = |kind| Sheet {
            name: e.name.clone(),
            kind,
            visibility: e.visibility,
            protected: false,
            rows: vec![],
            merged: vec![],
            arrays: vec![],
            hidden_cols: vec![],
            fixed: vec![],
        };
        let Some(rel) = rel else {
            sheets.push(empty(kind));
            continue;
        };
        if kind == SheetKind::Chart {
            sheets.push(empty(kind));
            continue;
        }
        let xml = pkg
            .text(&rel.target, "工作表")?
            .ok_or(Error::Damaged { part: "工作表" })?;
        let sheet_rels = pkg
            .text(&rels_of(&rel.target), "工作表的关系")?
            .unwrap_or_default();
        let mut sheet = parse_sheet(&xml, &ctx)?;
        sheet.name = e.name;
        sheet.kind = kind;
        sheet.visibility = e.visibility;
        let srels = parse_rels(&sheet_rels, dir_of(&rel.target));
        if srels.iter().any(|r| r.kind == "pivotTable") && !sheet.fixed.contains(&Fixed::Pivot) {
            sheet.fixed.push(Fixed::Pivot);
        }
        if srels.iter().any(|r| r.kind == "comments") && !sheet.fixed.contains(&Fixed::Comments) {
            sheet.fixed.push(Fixed::Comments);
        }
        sheets.push(sheet);
    }
    Ok(Book {
        format,
        sheets,
        date1904,
        recalc,
    })
}

// ---------- 工作表 ----------

struct Ctx<'a> {
    strings: &'a [String],
    styles: &'a Styles,
    date1904: bool,
    recalc: bool,
    cancel: Option<&'a crate::Cancel>,
}

const DAMAGED: Error = Error::Damaged { part: "工作表" };

/// 一格读出来的原料。
#[derive(Default)]
struct RawCell {
    col: u32,
    s: u32,
    t: Option<String>,
    v: Option<String>,
    inline: Option<String>,
    f: Option<RawFormula>,
}

struct RawFormula {
    kind: Option<String>,
    text: String,
    si: Option<u32>,
    reference: Option<String>,
}

fn parse_sheet(xml: &str, ctx: &Ctx) -> Result<Sheet> {
    let mut sheet = Sheet {
        name: String::new(),
        kind: SheetKind::Worksheet,
        visibility: Visibility::Visible,
        protected: false,
        rows: vec![],
        merged: vec![],
        arrays: vec![],
        hidden_cols: vec![],
        fixed: vec![],
    };
    // 共享公式：si → (主格的列, 行, 写法)；子格先记下位置，最后补
    let mut masters: HashMap<u32, (u32, u32, String)> = HashMap::new();
    let mut children: Vec<(usize, usize, u32)> = vec![];
    let mut r = Reader::from_str(xml);
    let mut depth = 0usize;
    let mut in_data = false;
    let mut last_row = 0u32;
    loop {
        match r.read_event().map_err(|_| DAMAGED)? {
            Event::Start(e) => {
                let name = e.local_name();
                let name = name.as_ref();
                if in_data && name == "row" {
                    let (row, hidden) = row_attrs(&e, last_row);
                    last_row = row;
                    let raw = read_row(&mut r, xml)?;
                    push_row(
                        &mut sheet,
                        row,
                        hidden,
                        raw,
                        ctx,
                        &mut masters,
                        &mut children,
                    );
                    if sheet.rows.len() % 1000 == 0 {
                        if let Some(c) = ctx.cancel {
                            c.check()?;
                        }
                    }
                    continue;
                }
                if depth == 1 {
                    top_level(&mut sheet, name);
                    if name == "extLst" {
                        let end = e.to_end().into_owned();
                        r.read_to_end(end.name()).map_err(|_| DAMAGED)?;
                        continue;
                    }
                }
                match name {
                    "sheetData" => in_data = true,
                    "mergeCell" => sheet
                        .merged
                        .extend(attr(&e, "ref").and_then(|v| Area::parse(&v))),
                    "sheetProtection" => sheet.protected = protects(&e),
                    _ => {}
                }
                depth += 1;
            }
            Event::Empty(e) => {
                let name = e.local_name();
                let name = name.as_ref();
                if depth == 1 {
                    top_level(&mut sheet, name);
                }
                match name {
                    "row" if in_data => last_row = row_attrs(&e, last_row).0,
                    "col" => {
                        let num = |k: &str| attr(&e, k).and_then(|v| v.parse::<u32>().ok());
                        if matches!(attr(&e, "hidden").as_deref(), Some("1" | "true")) {
                            if let (Some(a), Some(b)) = (num("min"), num("max")) {
                                sheet.hidden_cols.push((a, b));
                            }
                        }
                    }
                    "mergeCell" => sheet
                        .merged
                        .extend(attr(&e, "ref").and_then(|v| Area::parse(&v))),
                    "sheetProtection" => sheet.protected = protects(&e),
                    _ => {}
                }
            }
            Event::End(e) => {
                depth = depth.saturating_sub(1);
                if e.local_name().as_ref() == "sheetData" {
                    in_data = false;
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    for (ri, ci, si) in children {
        let (row, col) = (sheet.rows[ri].row, sheet.rows[ri].cells[ci].col);
        if let Some((mc, mr, text)) = masters.get(&si) {
            sheet.rows[ri].cells[ci].formula = Some(no_prefix(&translate(
                text,
                col as i64 - *mc as i64,
                row as i64 - *mr as i64,
            )));
        } else {
            // 找不到主格：当没有公式
            sheet.rows[ri].cells[ci].formula = None;
            sheet.rows[ri].cells[ci].stale = false;
        }
    }
    sheet.rows.retain(|r| !r.cells.is_empty());
    sheet.rows.sort_by_key(|r| r.row);
    Ok(sheet)
}

fn protects(e: &BytesStart) -> bool {
    matches!(attr(e, "sheet").as_deref(), Some("1" | "true"))
}

/// 工作表直属的元素里，让表只能改格子的那几种。
fn top_level(sheet: &mut Sheet, name: &str) {
    let fixed = match name {
        "drawing" => Fixed::Drawing,
        "legacyDrawing" => Fixed::Comments,
        "tableParts" => Fixed::Table,
        "extLst" => Fixed::Extension,
        _ => return,
    };
    if !sheet.fixed.contains(&fixed) {
        sheet.fixed.push(fixed);
    }
}

fn row_attrs(e: &BytesStart, last: u32) -> (u32, bool) {
    let row = attr(e, "r")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(last + 1);
    (
        row,
        matches!(attr(e, "hidden").as_deref(), Some("1" | "true")),
    )
}

/// 读到 `</row>`，交回这一行的格子原料。
fn read_row(r: &mut Reader<&[u8]>, xml: &str) -> Result<Vec<RawCell>> {
    let mut cells: Vec<RawCell> = vec![];
    loop {
        match r.read_event().map_err(|_| DAMAGED)? {
            Event::Start(e) if e.local_name().as_ref() == "c" => {
                let mut c = cell_attrs(&e, cells.last());
                read_children(r, xml, &mut c)?;
                cells.push(c);
            }
            Event::Empty(e) if e.local_name().as_ref() == "c" => {
                let c = cell_attrs(&e, cells.last());
                cells.push(c);
            }
            Event::End(e) if e.local_name().as_ref() == "row" => return Ok(cells),
            Event::Eof => return Err(DAMAGED),
            _ => {}
        }
    }
}

fn cell_attrs(e: &BytesStart, prev: Option<&RawCell>) -> RawCell {
    let col = attr(e, "r")
        .and_then(|v| parse_cell(&v))
        .map(|(c, _)| c)
        .unwrap_or_else(|| prev.map_or(1, |c| c.col + 1));
    RawCell {
        col,
        s: attr(e, "s").and_then(|v| v.parse().ok()).unwrap_or(0),
        t: attr(e, "t"),
        ..RawCell::default()
    }
}

fn read_children(r: &mut Reader<&[u8]>, xml: &str, c: &mut RawCell) -> Result<()> {
    loop {
        match r.read_event().map_err(|_| DAMAGED)? {
            Event::Start(e) => {
                let name = e.local_name().as_ref().to_string();
                let f = (name == "f").then(|| formula_attrs(&e));
                let end = e.to_end().into_owned();
                let span = r.read_to_end(end.name()).map_err(|_| DAMAGED)?;
                let inner = &xml[span.start as usize..span.end as usize];
                match name.as_str() {
                    "f" => {
                        c.f = f.map(|mut x| {
                            x.text = unesc(inner);
                            x
                        })
                    }
                    "v" => c.v = Some(unesc(inner)),
                    "is" => c.inline = Some(t_text(inner)),
                    _ => {}
                }
            }
            Event::Empty(e) => match e.local_name().as_ref() {
                "f" => c.f = Some(formula_attrs(&e)),
                "v" => c.v = Some(String::new()),
                "is" => c.inline = Some(String::new()),
                _ => {}
            },
            Event::End(e) if e.local_name().as_ref() == "c" => return Ok(()),
            Event::Eof => return Err(DAMAGED),
            _ => {}
        }
    }
}

fn formula_attrs(e: &BytesStart) -> RawFormula {
    RawFormula {
        kind: attr(e, "t"),
        text: String::new(),
        si: attr(e, "si").and_then(|v| v.parse().ok()),
        reference: attr(e, "ref"),
    }
}

/// 原料 → 这一行的格子；空的（没值没公式）不留。
fn push_row(
    sheet: &mut Sheet,
    row: u32,
    hidden: bool,
    mut raw: Vec<RawCell>,
    ctx: &Ctx,
    masters: &mut HashMap<u32, (u32, u32, String)>,
    children: &mut Vec<(usize, usize, u32)>,
) {
    let ri = sheet.rows.len();
    // 照列排好（同一列写了两次的留第一个），子格记下的位置才对得上
    raw.sort_by_key(|c| c.col);
    raw.dedup_by_key(|c| c.col);
    let mut cells: Vec<Cell> = Vec::with_capacity(raw.len());
    for c in raw {
        let value = value_of(&c, ctx);
        let mut formula = None;
        let mut child = None;
        if let Some(f) = &c.f {
            match f.kind.as_deref() {
                Some("shared") => {
                    if let Some(si) = f.si {
                        if f.text.trim().is_empty() {
                            child = Some(si);
                        } else {
                            masters.entry(si).or_insert((c.col, row, f.text.clone()));
                            formula = Some(no_prefix(&f.text));
                        }
                    }
                }
                Some("array") => {
                    if let Some(a) = f.reference.as_deref().and_then(Area::parse) {
                        sheet.arrays.push(a);
                    }
                    formula = (!f.text.trim().is_empty()).then(|| no_prefix(&f.text));
                }
                // 模拟运算表：没有写法，当值读
                Some("dataTable") => {}
                _ => formula = (!f.text.trim().is_empty()).then(|| no_prefix(&f.text)),
            }
        }
        let has_formula = formula.is_some() || child.is_some();
        let stale = has_formula && (ctx.recalc || c.v.is_none());
        let cell = Cell {
            col: c.col,
            value,
            formula,
            stale,
        };
        if !has_formula && cell.is_blank() {
            continue;
        }
        if let Some(si) = child {
            children.push((ri, cells.len(), si));
        }
        cells.push(cell);
    }
    sheet.rows.push(Row { row, hidden, cells });
}

fn value_of(c: &RawCell, ctx: &Ctx) -> Value {
    let v = c.v.as_deref().unwrap_or("");
    match c.t.as_deref() {
        Some("s") => match v
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|i| ctx.strings.get(i))
        {
            Some(s) if !s.is_empty() => Value::Text(s.clone()),
            _ => Value::Empty,
        },
        Some("inlineStr") => match c.inline.as_deref() {
            Some(s) if !s.is_empty() => Value::Text(s.to_string()),
            _ if !v.is_empty() => Value::Text(ooxml_unescape(v)),
            _ => Value::Empty,
        },
        Some("str") => {
            if v.is_empty() {
                Value::Text(String::new())
            } else {
                Value::Text(ooxml_unescape(v))
            }
        }
        Some("e") => Value::Error(v.trim().to_string()),
        Some("b") => Value::Bool(matches!(v.trim(), "1" | "true" | "TRUE")),
        Some("d") => match parse_date(v) {
            Some(serial) => Value::Date {
                serial,
                time_only: matches!(ctx.styles.kind(c.s), NumKind::Date { time_only: true }),
            },
            None if v.trim().is_empty() => Value::Empty,
            None => Value::Text(v.trim().to_string()),
        },
        _ => {
            let raw = v.trim();
            if raw.is_empty() {
                return Value::Empty;
            }
            match raw.parse::<f64>() {
                Ok(x) => match ctx.styles.kind(c.s) {
                    NumKind::Date { time_only } => Value::Date {
                        serial: if ctx.date1904 { x + OFFSET_1904 } else { x },
                        time_only,
                    },
                    NumKind::Percent => Value::Percent(x),
                    NumKind::Plain => Value::Number(x),
                },
                Err(_) => Value::Text(raw.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_paths() {
        assert_eq!(unesc("a\r\nb\rc&#13;&amp;"), "a\nb\nc\r&");
        assert_eq!(ooxml_unescape("a_x000D_b_x005F_x000D_"), "a\rb_x000D_");
        assert_eq!(ooxml_unescape("_xD83D__xDE00_!"), "😀!");
        assert_eq!(ooxml_unescape("no_x00escape"), "no_x00escape");
        assert_eq!(
            resolve("xl/", "worksheets/sheet1.xml"),
            "xl/worksheets/sheet1.xml"
        );
        assert_eq!(
            resolve("xl/worksheets/", "../drawings/d1.xml"),
            "xl/drawings/d1.xml"
        );
        assert_eq!(
            resolve("xl/", "/xl/strings/shared.xml"),
            "xl/strings/shared.xml"
        );
        assert_eq!(rels_of("xl/workbook.xml"), "xl/_rels/workbook.xml.rels");
        assert_eq!(rels_of("workbook.xml"), "_rels/workbook.xml.rels");
        assert_eq!(
            percent_decoded("worksheets/sheet%201.xml"),
            "worksheets/sheet 1.xml"
        );
    }
}
