//! 真实副本的批量核对（手动跑，文件只在本机 `local/`，不进 Git）：
//!
//! ```sh
//! ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture
//! ```
//!
//! 每份：认格式、读进来、`outline`、每张表和 calamine 逐格对；流式读（开头、中间、最后几行）和整张读一样；
//! `grid`、`text` 和 Pomelo `read_table`、Pith `sheet_text` 的旧输出逐格比（差别按 DIFF.md 归类）。报告写进
//! `local/real-report.txt`。
#![cfg(feature = "samples")]

mod common;

use engine_excel::verify::against_calamine;
use engine_excel::{Book, Open, Read, SheetKind};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn real_files(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                // 旧代码的对照不算
                if p.file_name().is_some_and(|n| n != "baseline") {
                    stack.push(p);
                }
            } else if p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_lowercase().as_str(),
                    "xlsx" | "xlsm" | "xls" | "xlsb" | "ods" | "csv" | "tsv" | "numbers"
                )
            }) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

#[test]
#[ignore]
fn real_copies() {
    let root = PathBuf::from(std::env::var("ENGINE_EXCEL_REAL").expect("ENGINE_EXCEL_REAL=<目录>"));
    let mut report = String::new();
    let (mut read, mut refused, mut problems, mut pomelo_lines) = (0, 0, 0, 0);
    let (mut stream_bad, mut kinds, mut odd) = (0, BTreeMap::new(), 0usize);
    for path in real_files(&root) {
        let rel = path
            .strip_prefix(&root)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        let bytes = std::fs::read(&path).unwrap();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let started = Instant::now();
        let opened = std::panic::catch_unwind(|| Book::open(&bytes, &Open::new(&name)));
        let ms = started.elapsed().as_millis();
        match opened {
            Err(_) => panic!("{rel}：读的时候崩溃了"),
            Ok(Err(e)) => {
                refused += 1;
                report.push_str(&format!("\n## {rel}\n{}：{e}\n", e.kind()));
            }
            Ok(Ok(book)) => {
                read += 1;
                let sheets: Vec<engine_excel::Sheet> = (0..book.sheets.len())
                    .map(|i| book.sheet_at(i).unwrap())
                    .collect();
                let cells: usize = sheets
                    .iter()
                    .flat_map(|s| &s.rows)
                    .map(|r| r.cells.len())
                    .sum();
                report.push_str(&format!(
                    "\n## {rel}（{} 格，{ms} ms）\n{}\n",
                    cells,
                    book.outline().unwrap().text()
                ));
                // 和 Pomelo 的旧读法逐行比（对照由 tests/baseline.rs 的 old_code_on_real_copies 先写好）
                let saved = root.join("baseline").join(format!("{rel}.txt"));
                if let Ok(saved) = std::fs::read_to_string(&saved) {
                    let mut differ = vec![];
                    for sheet in &sheets {
                        let title = format!("## pomelo excel.rs · read_rows「{}」\n", sheet.name);
                        let Some(at) = saved.find(&title) else {
                            continue;
                        };
                        let body = &saved[at + title.len()..];
                        let body = &body[..body.find("\n## ").unwrap_or(body.len())];
                        let theirs: Vec<&str> = body.lines().filter(|l| !l.is_empty()).collect();
                        let ours: Vec<String> = sheet.rows.iter().map(|r| r.line()).collect();
                        for (i, line) in ours.iter().enumerate() {
                            if theirs.get(i) != Some(&line.as_str()) {
                                differ.push(format!(
                                    "「{}」\n  Pomelo：{}\n  引擎：  {line}",
                                    sheet.name,
                                    theirs.get(i).unwrap_or(&"")
                                ));
                            }
                        }
                        if theirs.len() > ours.len() {
                            differ.push(format!(
                                "「{}」Pomelo 多 {} 行",
                                sheet.name,
                                theirs.len() - ours.len()
                            ));
                        }
                    }
                    if saved.contains("## pomelo excel.rs · Book::open\n错误") {
                        report.push_str("Pomelo 打不开这份\n");
                    }
                    pomelo_lines += differ.len();
                    for d in differ.iter().take(5) {
                        report.push_str(&format!("和 Pomelo 不同：{d}\n"));
                    }
                    if differ.len() > 5 {
                        report
                            .push_str(&format!("……和 Pomelo 不同的还有 {} 行\n", differ.len() - 5));
                    }
                }
                // 流式读：开头、中间、最后几行，和整张读进来的一样；outline 的数对得上
                let outline = book.outline().unwrap();
                for (i, s) in sheets.iter().enumerate() {
                    let o = &outline.sheets[i];
                    if (o.rows, o.last_row, o.header_row)
                        != (s.rows_with_content(), s.last_row(), s.header_row())
                    {
                        stream_bad += 1;
                        report.push_str(&format!("outline 和整张读不一样：「{}」\n", s.name));
                    }
                    if s.kind == SheetKind::Chart || s.rows.is_empty() {
                        continue;
                    }
                    let n = s.rows.len();
                    for k in [0, n / 2, n.saturating_sub(5)] {
                        let want = &s.rows[k..(k + 5).min(n)];
                        let got = book
                            .read(&Read {
                                sheet: s.name.clone(),
                                rows: Some(format!("{}-{}", want[0].row, want.last().unwrap().row)),
                                limit: Some(1000),
                                max_chars: Some(100_000),
                                ..Read::default()
                            })
                            .unwrap();
                        if got.rows != want {
                            stream_bad += 1;
                            report.push_str(&format!(
                                "流式读和整张读不一样：「{}」第 {} 行起\n",
                                s.name, want[0].row
                            ));
                        }
                    }
                }
                // grid、text 和旧代码逐格比
                if let Ok(saved) =
                    std::fs::read_to_string(root.join("baseline").join(format!("{rel}.txt")))
                {
                    let mut wrong = vec![];
                    if let Some(body) = common::section(&saved, "pomelo office.rs · read_table")
                        && !body.starts_with("错误")
                    {
                        for (name, theirs) in common::pomelo_tables(body) {
                            if let Ok(g) = book.grid(&name) {
                                let ours: Vec<Vec<String>> =
                                    g.rows.iter().map(|r| r.cells.clone()).collect();
                                common::compare_cells(
                                    &format!("「{name}」read_table"),
                                    &theirs,
                                    &ours,
                                    &mut kinds,
                                    &mut wrong,
                                );
                            }
                        }
                    }
                    if let Some(body) = common::section(&saved, "pith content.rs · sheet_text")
                        && !body.starts_with("错误")
                    {
                        let theirs = common::tab_sheets(body);
                        let ours = common::tab_sheets(&book.text().unwrap());
                        for (name, t) in &theirs {
                            match ours.iter().find(|(n, _)| n == name) {
                                Some((_, o)) => common::compare_cells(
                                    &format!("「{name}」sheet_text"),
                                    t,
                                    o,
                                    &mut kinds,
                                    &mut wrong,
                                ),
                                None => {
                                    wrong.push(format!("「{name}」sheet_text：本引擎没有这张表"))
                                }
                            }
                        }
                    }
                    odd += wrong.len();
                    for w in wrong.iter().take(5) {
                        report.push_str(&format!("和旧代码不同、归不了类：{w}\n"));
                    }
                    if wrong.len() > 5 {
                        report.push_str(&format!("……归不了类的还有 {} 处\n", wrong.len() - 5));
                    }
                }
                match against_calamine(&bytes, &book) {
                    Ok(list) => {
                        problems += list.len();
                        for p in list.iter().take(30) {
                            report.push_str(&format!("对不上：{p}\n"));
                        }
                        if list.len() > 30 {
                            report.push_str(&format!("……还有 {} 处\n", list.len() - 30));
                        }
                    }
                    Err(e) => report.push_str(&format!("calamine 打不开：{e}\n")),
                }
            }
        }
    }
    let summary = format!(
        "读了 {read} 份，没读（报错或还不支持）{refused} 份，和 calamine 对不上 {problems} 处，和 Pomelo 的读法不同 {pomelo_lines} 行；\
         流式读和整张读不一样 {stream_bad} 处；grid、text 和旧代码不同、归不了类 {odd} 处，归了类的 {kinds:?}\n"
    );
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("local/real-report.txt");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(&out, format!("{summary}{report}")).unwrap();
    println!("{summary}报告：{}", out.display());
}
