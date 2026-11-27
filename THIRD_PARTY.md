# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。标「计划」的是 v0.2.0 要引的，引入时补上确切版本和许可证。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `zip` | 计划 | MIT | 读写 .xlsx 的包，没改的部件按原压缩字节复制 | [crate](https://crates.io/crates/zip) |
| `quick-xml` | 计划 | MIT | 读写工作表、共享字符串、样式的 XML，没改的格子留原 XML | [crate](https://crates.io/crates/quick-xml) |
| `calamine` | 计划（Pith 用 0.38） | MIT | 读 .xls、.xlsb、.ods；写出后独立核对用的另一个读法 | [crate](https://crates.io/crates/calamine) |
| `encoding_rs` | 计划 | (Apache-2.0 OR MIT) AND BSD-3-Clause | CSV 的 BOM、GBK / GB18030、Big5、UTF-16 解码 | [crate](https://crates.io/crates/encoding_rs) |
| `chardetng` | 计划 | Apache-2.0 OR MIT | CSV 没有 BOM、不是 UTF-8 时猜编码 | [crate](https://crates.io/crates/chardetng) |
| `serde`、`serde_json` | 计划 | MIT OR Apache-2.0 | 改动（`Op`）、工具参数、结构化结果 | [crate](https://crates.io/crates/serde) |
| `engine-core` | 计划 | UNLICENSED | 工具清单、调用、命令行、find | [repo](https://github.com/elenskye/engine-core) |
