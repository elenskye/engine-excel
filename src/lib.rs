//! engine-excel：Pith、Pomelo 共用的表格引擎。
//!
//! v0.1.0 只有计划和骨架，还没有可用的接口；设计见 `docs/design.md`，版本见 `ROADMAP.md`。

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.1.0");
    }
}
