# 第三方依赖

引入依赖时在这里登记一行（`CLAUDE.md`「五」）。版本写成 `^x.y.z`（`Cargo.toml`），这里记引入时锁定的版本。

| 名称 | 版本 | 许可证 | 用途 | 链接 |
| --- | --- | --- | --- | --- |
| `zip` | 9.8.2（feature `deflate-flate2-zlib-rs`） | MIT | 读 .xlsx 的包；v0.3 写回时没改的部件按原压缩字节复制 | [crate](https://crates.io/crates/zip) |
| `quick-xml` | 0.42.0 | MIT | 读工作表、共享字符串、样式的 XML；v0.3 写回时没改的格子留原 XML | [crate](https://crates.io/crates/quick-xml) |
| `calamine` | 0.38.0 | MIT | 独立核对用的另一个读法（`verify`）；v0.2 Phase 4 起读 .xls、.xlsb、.ods | [crate](https://crates.io/crates/calamine) |
| `encoding_rs` | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | XML 部件的 UTF-16；sniff 认网页、Excel 2003 XML 时解开头；样本里写 GBK、Big5 的 CSV（CSV 的编码识别用 engine-core 的） | [crate](https://crates.io/crates/encoding_rs) |
| `memchr` | 2.8.3 | Unlicense OR MIT | 流式读一张表时停下以后按字节找 `</sheetData>`，跳过余下的行（quick-xml 本来就用它） | [crate](https://crates.io/crates/memchr) |
| `serde`、`serde_json` | 1.0.229、1.0.154 | MIT OR Apache-2.0 | 结构化结果（`Outline`、`Sheet`、`Cell` 能序列化）；工具参数（Phase 5） | [crate](https://crates.io/crates/serde) |
| `engine-core` | v0.3.0（feature `encoding`；tag 推上去之前指本机 `../engine-core`） | UNLICENSED | CSV 的编码识别（Phase 4 起）；工具清单、调用、命令行、find（Phase 5） | [repo](https://github.com/elenskye/engine-core) |

测试里的旧代码对照（`tests/baseline/`）是 Pomelo、Pith 自己的代码，同一个站主，不是第三方。
