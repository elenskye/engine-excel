//! 真实副本的批量核对（手动跑，文件只在本机 `local/`，不进 Git）：
//!
//! ```sh
//! ENGINE_EXCEL_REAL=local cargo test --release --features samples --test real -- --ignored --nocapture
//! ```
//!
//! 每份：认格式、读进来、`outline`、每张表和 calamine 逐格对。报告写进 `local/real-report.txt`。
//! .xls、.xlsb、.ods、CSV、Numbers 在 v0.2 Phase 4 之前只记「还不支持」。
#![cfg(feature = "samples")]

use engine_excel::verify::against_calamine;
use engine_excel::{Book, Open};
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
                let cells: usize = book
                    .sheets
                    .iter()
                    .flat_map(|s| &s.rows)
                    .map(|r| r.cells.len())
                    .sum();
                report.push_str(&format!(
                    "\n## {rel}（{} 格，{ms} ms）\n{}\n",
                    cells,
                    book.outline().text()
                ));
                // 和 Pomelo 的旧读法逐行比（对照由 tests/baseline.rs 的 old_code_on_real_copies 先写好）
                let saved = root.join("baseline").join(format!("{rel}.txt"));
                if let Ok(saved) = std::fs::read_to_string(&saved) {
                    let mut differ = vec![];
                    for sheet in &book.sheets {
                        let title = format!("## pomelo excel.rs · read_rows「{}」\n", sheet.name);
                        let Some(at) = saved.find(&title) else {
                            continue;
                        };
                        let body = &saved[at + title.len()..];
                        let body = &body[..body.find("\n## ").unwrap_or(body.len())];
                        let theirs: Vec<&str> = body.lines().filter(|l| !l.is_empty()).collect();
                        let ours: Vec<String> = sheet.rows.iter().map(|r| sheet.line(r)).collect();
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
        "读了 {read} 份，没读（报错或还不支持）{refused} 份，和 calamine 对不上 {problems} 处，和 Pomelo 的读法不同 {pomelo_lines} 行\n"
    );
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("local/real-report.txt");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(&out, format!("{summary}{report}")).unwrap();
    println!("{summary}报告：{}", out.display());
}
