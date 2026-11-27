//! engine-excel：Pith、Pomelo 共用的表格引擎。
//!
//! v0.2 Phase 1：只有样本（feature `samples`）；读的接口在 Phase 2。设计见 `docs/design.md`，版本见 `ROADMAP.md`。

#[cfg(feature = "samples")]
pub mod samples;

/// 引擎版本，和 `Cargo.toml` 一致。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_manifest() {
        assert_eq!(super::VERSION, "0.2.0");
    }
}
