//! 几个测试共用的：对照文件的读法、和 Pomelo 有意不同的地方、样本清单、差别的归类。
#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// 对照文件里一节的内容。
pub fn section<'a>(saved: &'a str, title: &str) -> Option<&'a str> {
    let start = saved.find(&format!("## {title}\n"))? + title.len() + 4;
    let end = saved[start..]
        .find("\n## ")
        .map_or(saved.len(), |i| start + i);
    Some(saved[start..end].trim_end_matches('\n'))
}

/// 和 Pomelo 不一样、而且是有意的（每条的原因见 DIFF.md）：(样本, 表, 行号, Pomelo 的, 本引擎的)。行号 0 是 outline。
pub const EXPECTED: &[(&str, &str, u32, &str, &str)] = &[
    (
        "xlsx/kinds.xlsx",
        "格子",
        23,
        "23：A=没存结果的公式 | B==SUM(B6:B7)",
        "23：A=没存结果的公式 | B==SUM(B6:B7)（结果待 Excel 重算）",
    ),
    (
        "xlsx/kinds.xlsx",
        "格子",
        32,
        "32：A=序号 1（1900-01-01） | B=1899-12-31",
        "32：A=序号 1（1900-01-01） | B=1900-01-01",
    ),
    (
        "xlsx/kinds.xlsx",
        "格子",
        33,
        "33：A=序号 59（1900-02-28） | B=1900-02-27",
        "33：A=序号 59（1900-02-28） | B=1900-02-28",
    ),
    (
        "xlsx/kinds.xlsx",
        "格子",
        34,
        "34：A=序号 60（Excel 的 1900-02-29） | B=1900-02-28",
        "34：A=序号 60（Excel 的 1900-02-29） | B=1900-02-29",
    ),
    (
        "xlsx/date1904.xlsx",
        "日期",
        4,
        "4：A=序号 0 | B=00:00",
        "4：A=序号 0 | B=1904-01-01",
    ),
    (
        "xlsx/recalc.xlsx",
        "预算",
        4,
        "4：A=合计 | B==SUM(B2:B3)（结果 3120.5）",
        "4：A=合计 | B==SUM(B2:B3)（结果待 Excel 重算）",
    ),
    (
        "xlsx/odd.xlsx",
        "别的程序",
        0,
        "别的程序 2 行，到第 5 行、C 列（）",
        "别的程序 3 行，到第 5 行、C 列（）",
    ),
    ("xlsx/odd.xlsx", "别的程序", 1, "", "1：A=名字 | B=数量"),
    (
        "xlsx/odd.xlsx",
        "别的程序",
        2,
        "2：B= 42 ",
        "2：A=苹果 | B=42",
    ),
    (
        "xlsx/odd.xlsx",
        "别的程序",
        5,
        "5：B=2026-10-01T12:00:00 | C=跟在 B5 后面",
        "5：B=2026-10-01 12:00 | C=跟在 B5 后面",
    ),
];

/// 样本（生成的 + `samples/fixed/` 里借 Excel 转的）：(路径, 字节)。`fixed/locked.xlsx` 不算（打不开）。
pub fn all_samples() -> Vec<(String, Vec<u8>)> {
    let mut all: Vec<(String, Vec<u8>)> = engine_excel::samples::all()
        .into_iter()
        .map(|s| (s.path.to_string(), s.bytes))
        .collect();
    let fixed = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/fixed");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&fixed)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e != "md"))
        .filter(|p| {
            !p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("locked")
        })
        .collect();
    files.sort();
    for p in files {
        all.push((
            format!("fixed/{}", p.file_name().unwrap().to_string_lossy()),
            std::fs::read(&p).unwrap(),
        ));
    }
    all
}

/// 旧代码在这份样本上的输出（`tests/fixtures/baseline/`）。
pub fn saved(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/baseline")
        .join(format!("{}.txt", path.replace('/', "__")));
    std::fs::read_to_string(file).unwrap()
}

/// Pomelo `read_table` 的输出：`### 表名（n 行数据）` 下面每行一个 JSON 数组。
pub fn pomelo_tables(body: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let mut out: Vec<(String, Vec<Vec<String>>)> = vec![];
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix("### ") {
            let name = rest.rsplit_once('（').map_or(rest, |(n, _)| n);
            out.push((name.to_string(), vec![]));
        } else if let Some(last) = out.last_mut() {
            last.1.push(serde_json::from_str(line).unwrap());
        }
    }
    out
}

/// Pith `sheet_text` 的样子：表名一行，下面每行制表符隔开，表和表之间空一行。
pub fn tab_sheets(text: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let mut out: Vec<(String, Vec<Vec<String>>)> = vec![];
    let mut fresh = true;
    for line in text.lines() {
        if line.is_empty() {
            fresh = true;
            continue;
        }
        if fresh {
            out.push((line.to_string(), vec![]));
            fresh = false;
        } else {
            out.last_mut()
                .unwrap()
                .1
                .push(line.split('\t').map(String::from).collect());
        }
    }
    out
}

/// Markdown 表格的一行：`| a | b |` → [a, b]；前面的 `N. ` 或第一格的行号另交。
pub fn markdown_cells(line: &str) -> (Option<String>, Vec<String>) {
    let (num, rest) = match line.split_once(". | ") {
        Some((n, r)) if n.chars().all(|c| c.is_ascii_digit()) => {
            (Some(n.to_string()), format!("| {r}"))
        }
        _ => (None, line.to_string()),
    };
    let inner = rest.trim().trim_start_matches('|').trim_end_matches('|');
    let cells: Vec<String> = inner.split(" | ").map(|c| c.trim().to_string()).collect();
    (num, cells)
}

/// 旧代码和本引擎同一格写得不一样时，归到哪一类有意的差别（DIFF.md 里一类一行）；归不了交 `None`。
pub fn why(theirs: &str, ours: &str) -> Option<&'static str> {
    use engine_excel::{date_text, number_text};
    let num = |s: &str| s.trim().parse::<f64>().ok();
    if ours.ends_with("（待 Excel 重算）") {
        return Some("没存结果的公式写「待 Excel 重算」");
    }
    if let Some(x) = num(theirs) {
        for offset in [0.0, engine_excel::OFFSET_1904] {
            for time_only in [false, true] {
                if date_text(x + offset, time_only).as_deref() == Some(ours) {
                    return Some("日期写成日期（旧代码经 calamine 写序号）");
                }
            }
        }
        if let Some(p) = ours.strip_suffix('%')
            && let Ok(p) = p.parse::<f64>()
            && (p - x * 100.0).abs() < 1e-6
        {
            return Some("百分比写成 12.5%（旧代码写 0.125）");
        }
        if num(ours).is_some_and(|y| y == x || number_text(x) == ours) {
            return Some("数字收掉浮点误差、按值写（0.30000000000000004 → 0.3）");
        }
    }
    if matches!((theirs, ours), ("true", "TRUE") | ("false", "FALSE")) {
        return Some("布尔写 TRUE、FALSE（旧代码经 calamine 写 true、false）");
    }
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat(theirs) == flat(ours) {
        return Some("grid 留格子里原样的换行和空白（旧代码压成一行）");
    }
    if flat(theirs) == flat(ours).replace('|', "/") {
        return Some("grid 留原样的 |（旧代码换成 /）");
    }
    if let Some(cut) = theirs.strip_suffix('…')
        && flat(ours).replace('|', "/").starts_with(cut)
    {
        return Some("grid 不截断长格子（旧代码截到 200 字）");
    }
    None
}

/// 两张表逐格比：不一样的按 [`why`] 归类计数，归不了的记进 `odd`。
pub fn compare_cells(
    at: &str,
    theirs: &[Vec<String>],
    ours: &[Vec<String>],
    kinds: &mut std::collections::BTreeMap<&'static str, usize>,
    odd: &mut Vec<String>,
) {
    if theirs.len() != ours.len() {
        odd.push(format!(
            "{at}：旧代码 {} 行，本引擎 {} 行",
            theirs.len(),
            ours.len()
        ));
    }
    // 旧代码从 calamine 的范围起（左边可能有几列全是空的），本引擎从第一列有字的起
    let lead = |rows: &[Vec<String>]| {
        rows.iter()
            .map(|r| r.iter().take_while(|c| c.is_empty()).count())
            .min()
            .unwrap_or(0)
    };
    let shift = if lead(ours) == 0 { lead(theirs) } else { 0 };
    if shift > 0 {
        *kinds
            .entry("grid、text 从第一列有字的列起（旧代码从 calamine 的范围起，左边多几列空的）")
            .or_default() += 1;
    }
    let theirs: Vec<Vec<String>> = theirs
        .iter()
        .map(|r| r[shift.min(r.len())..].to_vec())
        .collect();
    for (i, (t, o)) in theirs.iter().zip(ours).enumerate() {
        let n = t.len().max(o.len());
        for j in 0..n {
            let a = t.get(j).map_or("", String::as_str);
            let b = o.get(j).map_or("", String::as_str);
            if a == b {
                continue;
            }
            match why(a, b) {
                Some(k) => *kinds.entry(k).or_default() += 1,
                None => odd.push(format!(
                    "{at} 第 {} 行第 {} 格：旧 {a:?}，新 {b:?}",
                    i + 1,
                    j + 1
                )),
            }
        }
    }
}
