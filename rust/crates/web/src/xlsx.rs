//! A spreadsheet written as the smallest .xlsx that Excel, `LibreOffice` and Google Sheets all
//! open, as `xlsx.ts` writes it for the TypeScript site: one worksheet of text and whole numbers,
//! with cells that can be bold or a day. It is written by hand rather than with a library because
//! that is all the rankings file needs, and a library to write it would be a dependency for one
//! file.
//!
//! An .xlsx is a zip of XML parts. The zip is written with nothing compressed, since the file is a
//! few kilobytes and a reader opens a stored entry as it does a deflated one.

use std::fmt::Write as _;

/// What a cell holds: text, a whole number, or nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Nothing, which is no cell at all.
    Nothing,
    /// Text.
    Text(String),
    /// A whole number.
    Number(i64),
}

/// One cell, and how it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// What it holds.
    pub value: Value,
    /// Whether it is drawn in bold.
    pub bold: bool,
    /// Whether a number is a day, as a spreadsheet counts them: the days since 30 December 1899.
    /// Drawn as the reader's own short date, so that Excel sorts and calculates with it as a date
    /// and not as text.
    pub date: bool,
}

impl Cell {
    /// A cell of text, drawn plainly.
    #[must_use]
    pub fn text(text: &str) -> Self {
        Self {
            value: Value::Text(text.to_owned()),
            bold: false,
            date: false,
        }
    }

    /// A cell of text, drawn in bold.
    #[must_use]
    pub fn bold(text: &str) -> Self {
        Self {
            bold: true,
            ..Self::text(text)
        }
    }

    /// A cell of a whole number, drawn plainly.
    #[must_use]
    pub fn number(number: i64) -> Self {
        Self {
            value: Value::Number(number),
            bold: false,
            date: false,
        }
    }

    /// A cell of a day, counted as a spreadsheet counts them.
    #[must_use]
    pub fn day(days: i64) -> Self {
        Self {
            date: true,
            ..Self::number(days)
        }
    }
}

fn xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// A column's letter: A, B, ... Z, AA. A rankings file has nine at most.
fn letter_of(column: usize) -> String {
    let mut letters = Vec::new();
    let mut at = column + 1;
    while at > 0 {
        let remainder = (at - 1) % 26;
        letters.push(char::from(b'A' + u8::try_from(remainder).unwrap_or(0)));
        at = (at - 1) / 26;
    }
    letters.iter().rev().collect()
}

// A worksheet name may not have : \ / ? * [ ] and is at most 31 characters.
fn sheet_name_of(name: &str) -> String {
    let named: String = name
        .chars()
        .map(|letter| {
            if ":\\/?*[]".contains(letter) {
                '-'
            } else {
                letter
            }
        })
        .take(31)
        .collect();
    if named.is_empty() {
        "Sheet1".to_owned()
    } else {
        named
    }
}

fn cell_xml(cell: &Cell, at: &str) -> String {
    let style = if cell.date {
        r#" s="2""#
    } else if cell.bold {
        r#" s="1""#
    } else {
        ""
    };
    match &cell.value {
        Value::Nothing => String::new(),
        Value::Text(text) if text.is_empty() => String::new(),
        Value::Number(number) => format!(r#"<c r="{at}"{style}><v>{number}</v></c>"#),
        Value::Text(text) => format!(
            r#"<c r="{at}"{style} t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
            xml(text)
        ),
    }
}

fn worksheet_xml(rows: &[Vec<Cell>]) -> String {
    let written = rows
        .iter()
        .enumerate()
        .fold(String::new(), |mut written, (at, row)| {
            let number = at + 1;
            let cells: String = row
                .iter()
                .enumerate()
                .map(|(column, cell)| cell_xml(cell, &format!("{}{number}", letter_of(column))))
                .collect();
            let _ = write!(written, r#"<row r="{number}">{cells}</row>"#);
            written
        });
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>{written}</sheetData></worksheet>"
    )
}

fn parts(sheet_name: &str, rows: &[Vec<Cell>]) -> Vec<(&'static str, String)> {
    vec![
        (
            "[Content_Types].xml",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/></Types>".to_owned(),
        ),
        (
            "_rels/.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>".to_owned(),
        ),
        (
            "xl/workbook.xml",
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"{}\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>",
                xml(&sheet_name_of(sheet_name))
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>".to_owned(),
        ),
        // Three cell formats: the default, bold, which a cell asks for as s="1", and a date in the
        // reader's short form (built-in format 14), as s="2".
        (
            "xl/styles.xml",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"3\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/><xf numFmtId=\"14\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs></styleSheet>".to_owned(),
        ),
        ("xl/worksheets/sheet1.xml", worksheet_xml(rows)),
    ]
}

// The CRC-32 a zip checks each entry by, the IEEE one, worked out a bit at a time, since the
// file is a few kilobytes and a table would be more to read for no time anybody would notice.
fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

// What a zip writes a count or a length as. A rankings file is never near the most a zip of this
// kind can hold, which is what it is held to.
fn short(value: usize) -> [u8; 2] {
    u16::try_from(value).unwrap_or(u16::MAX).to_le_bytes()
}

fn long(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes()
}

// A zip of stored entries: each a local header and its data, then the central directory that lists
// them, then the record that says where that starts.
fn zip_of(entries: &[(&str, String)]) -> Vec<u8> {
    let mut written = Vec::new();
    let mut central = Vec::new();
    for (name, text) in entries {
        let (name, data) = (name.as_bytes(), text.as_bytes());
        let checksum = crc32(data).to_le_bytes();
        let offset = written.len();
        written.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        written.extend_from_slice(&20_u16.to_le_bytes()); // version needed
        written.extend_from_slice(&0x0800_u16.to_le_bytes()); // names are UTF-8
        written.extend_from_slice(&0_u16.to_le_bytes()); // stored
        written.extend_from_slice(&0_u16.to_le_bytes()); // time
        written.extend_from_slice(&0x21_u16.to_le_bytes()); // date: 1 January 1980
        written.extend_from_slice(&checksum);
        written.extend_from_slice(&long(data.len()));
        written.extend_from_slice(&long(data.len()));
        written.extend_from_slice(&short(name.len()));
        written.extend_from_slice(&0_u16.to_le_bytes());
        written.extend_from_slice(name);
        written.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        central.extend_from_slice(&20_u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20_u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0x0800_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0_u16.to_le_bytes());
        central.extend_from_slice(&0x21_u16.to_le_bytes());
        central.extend_from_slice(&checksum);
        central.extend_from_slice(&long(data.len()));
        central.extend_from_slice(&long(data.len()));
        central.extend_from_slice(&short(name.len()));
        // No extra field, no comment, on the first disk, and no attributes.
        central.extend_from_slice(&[0; 12]);
        central.extend_from_slice(&long(offset));
        central.extend_from_slice(name);
    }
    let directory_at = written.len();
    let directory_length = central.len();
    written.extend_from_slice(&central);
    written.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    written.extend_from_slice(&[0; 4]);
    written.extend_from_slice(&short(entries.len()));
    written.extend_from_slice(&short(entries.len()));
    written.extend_from_slice(&long(directory_length));
    written.extend_from_slice(&long(directory_at));
    written.extend_from_slice(&[0; 2]);
    written
}

/// The .xlsx of a single worksheet called `sheet_name`, made of `rows`.
#[must_use]
pub fn xlsx_of(sheet_name: &str, rows: &[Vec<Cell>]) -> Vec<u8> {
    zip_of(&parts(sheet_name, rows))
}
