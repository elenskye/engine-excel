//! engine-excel：Pith、Pomelo 共用的表格引擎。
//!
//! v0.2 读 .xlsx（`Book::open`、`Book::outline`、每张表的行和格子）；读与查、CSV、旧格式、工具包和 find 在后面的
//! Phase。设计见 `docs/design.md`，版本见 `ROADMAP.md`。
//!
//! ```no_run
//! # fn main() -> engine_excel::Result<()> {
//! let bytes = std::fs::read("预算.xlsx").unwrap();
//! let book = engine_excel::Book::open(&bytes, &engine_excel::Open::new("预算.xlsx"))?;
//! println!("{}", book.outline().text());
//! let sheet = book.sheet("预算 表")?;
//! for row in &sheet.rows {
//!     println!("{}", sheet.line(row)); // 3：A=房租 | B=3000 | C=2026-10-01 | D==B3*2（结果 6000）
//! }
//! # Ok(())
//! # }
//! ```

pub mod addr;
mod book;
mod cancel;
mod error;
mod formula;
#[cfg(feature = "samples")]
pub mod samples;
mod sniff;
mod value;
pub mod verify;
mod xlsx;

pub use addr::Area;
pub use book::{
    Book, Fixed, Limits, Open, Outline, Row, Sheet, SheetKind, SheetOutline, Visibility,
};
pub use cancel::Cancel;
pub use error::{Error, Result};
pub use sniff::{Format, sniff};
pub use value::{Cell, Value, date_text, number_text, parse_date};

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.2.0");
    }
}
