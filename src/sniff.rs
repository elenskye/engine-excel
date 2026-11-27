//! 按内容认格式（扩展名只在内容说不清时参考：CSV）。

use crate::error::{Error, Result};
use serde::Serialize;
use std::io::{Cursor, Read};

/// 表格文件的格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Xlsx,
    /// 带宏的 .xlsx：宏只原样保留，从不执行。
    Xlsm,
    Xls,
    Xlsb,
    Ods,
    Csv,
    Numbers,
}

impl Format {
    /// 给人看的名字：`.xlsx`。
    pub fn label(self) -> &'static str {
        match self {
            Format::Xlsx => ".xlsx",
            Format::Xlsm => ".xlsm",
            Format::Xls => ".xls",
            Format::Xlsb => ".xlsb",
            Format::Ods => ".ods",
            Format::Csv => "CSV",
            Format::Numbers => ".numbers",
        }
    }
}

const OLE: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// 认格式。加了密码的 .xlsx（一个带 `EncryptedPackage` 的 OLE 文件）报 `Locked`。
pub fn sniff(bytes: &[u8], name: &str) -> Result<Format> {
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        return zip_format(bytes);
    }
    if bytes.starts_with(OLE) {
        if has_utf16(bytes, "EncryptedPackage") {
            return Err(Error::Locked);
        }
        if has_utf16(bytes, "Workbook") || has_utf16(bytes, "Book") {
            return Ok(Format::Xls);
        }
        return Err(Error::NotSpreadsheet);
    }
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if matches!(ext.as_str(), "csv" | "tsv") && !bytes.is_empty() {
        return Ok(Format::Csv);
    }
    Err(Error::NotSpreadsheet)
}

fn zip_format(bytes: &[u8]) -> Result<Format> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| Error::Damaged { part: "压缩包" })?;
    let names: Vec<String> = zip.file_names().flatten().map(|n| n.to_string()).collect();
    let has = |n: &str| names.iter().any(|x| x.eq_ignore_ascii_case(n));
    if let Ok(mut f) = zip.by_name("mimetype") {
        let mut m = String::new();
        let _ = f.by_ref().take(200).read_to_string(&mut m);
        if m.trim() == "application/vnd.oasis.opendocument.spreadsheet" {
            return Ok(Format::Ods);
        }
        return Err(Error::NotSpreadsheet);
    }
    if names
        .iter()
        .any(|n| n.starts_with("Index/") && n.ends_with(".iwa"))
        || has("Index.zip")
    {
        return Ok(Format::Numbers);
    }
    let types = text_of(&mut zip, "[Content_Types].xml");
    if names.iter().any(|n| n.ends_with("workbook.bin"))
        || types.contains("sheet.binary.macroEnabled")
        || types.contains("ms-excel.sheet.binary")
    {
        return Ok(Format::Xlsb);
    }
    let excel = types.contains("spreadsheetml")
        || types.contains("ms-excel")
        || names.iter().any(|n| n.starts_with("xl/"));
    if !excel {
        return Err(Error::NotSpreadsheet);
    }
    if types.contains("macroEnabled") || names.iter().any(|n| n.ends_with("vbaProject.bin")) {
        return Ok(Format::Xlsm);
    }
    Ok(Format::Xlsx)
}

fn text_of(zip: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> String {
    let mut out = String::new();
    if let Ok(f) = zip.by_name(name) {
        let _ = f.take(4 * 1024 * 1024).read_to_string(&mut out);
    }
    out
}

/// OLE 目录里的名字是 UTF-16 LE。
fn has_utf16(bytes: &[u8], name: &str) -> bool {
    let needle: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    bytes.windows(needle.len()).any(|w| w == needle.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_content() {
        assert_eq!(sniff(b"", "a.xlsx"), Err(Error::NotSpreadsheet));
        assert_eq!(sniff(b"a,b\n1,2\n", "a.csv"), Ok(Format::Csv));
        assert_eq!(sniff(b"a,b\n1,2\n", "a.txt"), Err(Error::NotSpreadsheet));
        assert_eq!(
            sniff(b"PK\x03\x04broken", "a.xlsx"),
            Err(Error::Damaged { part: "压缩包" })
        );
        let mut ole = OLE.to_vec();
        ole.extend("EncryptedPackage".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(sniff(&ole, "a.xlsx"), Err(Error::Locked));
        let mut xls = OLE.to_vec();
        xls.extend("Workbook".encode_utf16().flat_map(u16::to_le_bytes));
        assert_eq!(sniff(&xls, "a.xls"), Ok(Format::Xls));
        assert_eq!(sniff(OLE, "a.doc"), Err(Error::NotSpreadsheet));
    }
}
