//! The rankings file a scenario asked for, kept for the steps that read it. A module rather than a
//! steps file, so that the steps of the file's two kinds can share what they read without defining
//! a step twice. The TypeScript was `specs/web/public/rankings/theFile.ts`.
//!
//! Asked for with a plain request rather than the browser, since a file is saved rather than
//! shown, and a browser that is sent one as an attachment has no page to read it from.
use std::collections::HashMap;
use std::io::Read;
use std::sync::LazyLock;

use reqwest::header::HeaderMap;

use crate::support::world::WebWorld;

/// What the site answered a request for the file with.
#[derive(Clone, Debug)]
pub struct Given {
    /// The status the site answered with.
    pub status: u16,
    /// The headers it answered with.
    pub headers: HeaderMap,
    /// What it sent, as it sent it.
    pub bytes: Vec<u8>,
    /// Where it was found after any redirect, as a path.
    pub path: String,
}

impl Given {
    /// The header `name` of the answer, or nothing where it has none.
    pub fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
    }
}

/// One line of the file: a spreadsheet's first cell of the row, or a text file's line.
#[derive(Clone, Debug)]
pub struct Line {
    /// What the line says.
    pub text: String,
    /// Whether it is drawn in bold, which only a spreadsheet's line can be.
    pub bold: bool,
}

/// A cell of a spreadsheet's row, by its column's letter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    /// For a date, the day it is, as "2026-10-04", whatever it is drawn as.
    pub text: String,
    /// Whether it is drawn in bold, which the file asks for as style 1.
    pub bold: bool,
    /// Whether it is drawn as a date, which the file asks for as style 2.
    pub date: bool,
}

/// A spreadsheet's row: its cells by column letter.
pub type Row = HashMap<String, Cell>;

#[derive(Default)]
struct Kept {
    given: Option<Given>,
    lines: Vec<Line>,
    /// For a spreadsheet: each row's cells by column letter.
    rows: Vec<Row>,
    sheet_name: Option<String>,
}

// The run's client follows no redirect, so that what is read is what the site sent; a file is
// asked for as a reader's browser asks for it, which follows one to wherever the file is now. Like
// the run's, it goes through no proxy, since the site is on this machine.
static FOLLOWING: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("a client to ask for files with")
});

/// Asks for `path` on the scenario's site, following any redirect, and keeps what was given for
/// [`given_to`].
///
/// # Panics
///
/// Where the site does not answer.
pub async fn request(world: &mut WebWorld, path: &str) {
    let mut asking = FOLLOWING.get(format!("{}{path}", world.base_url));
    for (name, value) in &world.extra_headers {
        asking = asking.header(name, value);
    }
    let response = asking
        .send()
        .await
        .unwrap_or_else(|failure| panic!("{path} was not answered: {failure}"));
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let found_at = response.url().path().to_owned();
    let bytes = response
        .bytes()
        .await
        .unwrap_or_else(|failure| panic!("{path} could not be read: {failure}"))
        .to_vec();
    world.kept_mut::<Kept>().given = Some(Given {
        status,
        headers,
        bytes,
        path: found_at,
    });
}

/// What was last asked for.
///
/// # Panics
///
/// Where nothing was.
pub fn given_to(world: &WebWorld) -> &Given {
    world
        .kept::<Kept>()
        .and_then(|kept| kept.given.as_ref())
        .expect("No file was asked for.")
}

/// Whether what was given is a file to save.
pub fn is_a_file(given: &Given) -> bool {
    given.status == 200
        && given
            .header("content-disposition")
            .starts_with("attachment")
}

/// The name the file was given to be saved as.
///
/// # Panics
///
/// Where the name, once its escapes are decoded, is not UTF-8.
pub fn file_name_of(given: &Given) -> String {
    let disposition = given.header("content-disposition");
    let encoded = regex::Regex::new(r"filename\*=UTF-8''([^;]+)")
        .expect("the pattern")
        .captures(disposition)
        .map(|found| found[1].to_owned());
    if let Some(encoded) = encoded {
        return percent_decoded(&encoded);
    }
    regex::Regex::new(r#"filename="([^"]*)""#)
        .expect("the pattern")
        .captures(disposition)
        .map_or_else(String::new, |found| found[1].to_owned())
}

// What JavaScript's decodeURIComponent makes of `encoded`: each %XX a byte, and the bytes read as
// UTF-8.
fn percent_decoded(encoded: &str) -> String {
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte == b'%'
            && let Some(hex) = encoded.get(at + 1..at + 3)
            && let Ok(value) = u8::from_str_radix(hex, 16)
        {
            decoded.push(value);
            at += 3;
        } else {
            decoded.push(byte);
            at += 1;
        }
    }
    String::from_utf8(decoded).expect("The file's name is not UTF-8 once decoded.")
}

// Text file ----------------------------------------------------------------------------------

/// Keeps the lines of the text file given, which is `text` as it was written.
pub fn keep_text_file(world: &mut WebWorld, text: &str) {
    let lines = if text.is_empty() {
        Vec::new()
    } else {
        let trimmed = text
            .strip_suffix("\r\n")
            .or_else(|| text.strip_suffix('\n'))
            .unwrap_or(text);
        trimmed
            .split('\n')
            .map(|line| Line {
                text: line.strip_suffix('\r').unwrap_or(line).to_owned(),
                bold: false,
            })
            .collect()
    };
    world.kept_mut::<Kept>().lines = lines;
}

/// The text of the file given, which is what was asked for last: each byte a character, as
/// Latin-1 reads them.
///
/// # Panics
///
/// Where nothing was asked for.
pub fn text_given(world: &WebWorld) -> String {
    given_to(world)
        .bytes
        .iter()
        .map(|&byte| char::from(byte))
        .collect()
}

// Spreadsheet --------------------------------------------------------------------------------

fn u16_at(zip: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes([zip[at], zip[at + 1]]))
}

fn u32_at(zip: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([zip[at], zip[at + 1], zip[at + 2], zip[at + 3]])
}

fn offset_at(zip: &[u8], at: usize) -> usize {
    usize::try_from(u32_at(zip, at)).expect("an offset within the file")
}

// The entries of a zip, read from its central directory, each inflated where it was deflated:
// what a reader of the file does, and the only way to read a file written to be opened by
// somebody else's software.
fn zip_entries(zip: &[u8]) -> HashMap<String, String> {
    let mut entries = HashMap::new();
    let mut end = zip.len().checked_sub(22);
    while let Some(at) = end {
        if u32_at(zip, at) == 0x0605_4b50 {
            break;
        }
        end = at.checked_sub(1);
    }
    let end = end.expect("The file is not a zip.");
    let count = u16_at(zip, end + 10);
    let mut at = offset_at(zip, end + 16);
    for _ in 0..count {
        assert_eq!(u32_at(zip, at), 0x0201_4b50, "A bad central entry.");
        let method = u16_at(zip, at + 10);
        let size = offset_at(zip, at + 20);
        let name_length = u16_at(zip, at + 28);
        let extra_length = u16_at(zip, at + 30);
        let comment_length = u16_at(zip, at + 32);
        let local = offset_at(zip, at + 42);
        let name = String::from_utf8_lossy(&zip[at + 46..at + 46 + name_length]).into_owned();
        let data_at = local + 30 + u16_at(zip, local + 26) + u16_at(zip, local + 28);
        let stored = &zip[data_at..data_at + size];
        let contents = if method == 8 {
            let mut inflated = Vec::new();
            flate2::read::DeflateDecoder::new(stored)
                .read_to_end(&mut inflated)
                .unwrap_or_else(|failure| panic!("{name} could not be inflated: {failure}"));
            String::from_utf8_lossy(&inflated).into_owned()
        } else {
            String::from_utf8_lossy(stored).into_owned()
        };
        entries.insert(name, contents);
        at += 46 + name_length + extra_length + comment_length;
    }
    entries
}

fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

// The day `serial` is, counted as a spreadsheet counts days: 25569 days from 30 December 1899 to
// 1 January 1970.
fn day_of(serial: f64) -> String {
    let milliseconds = (serial - 25_569.0) * 86_400_000.0;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a day's serial is a whole number of days at most a few thousand years from 1970, \
                  so its milliseconds are far inside what an i64 holds"
    )]
    let milliseconds = milliseconds.round() as i64;
    let moment = jiff::Timestamp::from_millisecond(milliseconds)
        .unwrap_or_else(|failure| panic!("{serial} is not a day: {failure}"));
    moment.to_string()[..10].to_owned()
}

/// Keeps the spreadsheet given: each row's cells, and each row's first cell as a line, so that the
/// steps for a line read a spreadsheet as they read a text file. Rows and cells are as written, so
/// a row left empty is a line of nothing.
///
/// # Panics
///
/// Where what was given is not a spreadsheet, or a cell drawn as a date holds no day.
pub fn keep_spreadsheet(world: &mut WebWorld) {
    let entries = zip_entries(&given_to(world).bytes);
    let sheet = entries
        .get("xl/worksheets/sheet1.xml")
        .expect("The file has no worksheet.");
    let row_pattern = regex::Regex::new(r#"(?s)<row r="(\d+)">(.*?)</row>"#).expect("the pattern");
    let cell_pattern =
        regex::Regex::new(r#"(?s)<c r="([A-Z]+)\d+"((?: [a-z]+="[^"]*")*)>(.*?)</c>"#)
            .expect("the pattern");
    let inline_pattern = regex::Regex::new(r"(?s)<t[^>]*>(.*?)</t>").expect("the pattern");
    let number_pattern = regex::Regex::new(r"(?s)<v>(.*?)</v>").expect("the pattern");
    let mut rows: Vec<Option<Row>> = Vec::new();
    for row in row_pattern.captures_iter(sheet) {
        let mut cells = Row::new();
        for cell in cell_pattern.captures_iter(&row[2]) {
            let bold = cell[2].contains(r#" s="1""#);
            let date = cell[2].contains(r#" s="2""#);
            let inline = inline_pattern
                .captures(&cell[3])
                .map(|found| found[1].to_owned());
            let number = number_pattern
                .captures(&cell[3])
                .map(|found| found[1].to_owned());
            let serial = number
                .as_deref()
                .and_then(|number| number.parse::<f64>().ok());
            assert!(
                !date || serial.is_some_and(f64::is_finite),
                "A date cell holds {number:?}, which is not a day."
            );
            let text = match serial {
                Some(serial) if date => day_of(serial),
                _ => unescaped(&inline.or(number).unwrap_or_default()),
            };
            cells.insert(cell[1].to_owned(), Cell { text, bold, date });
        }
        let at: usize = row[1].parse().expect("a row's number");
        if rows.len() < at {
            rows.resize(at, None);
        }
        rows[at - 1] = Some(cells);
    }
    let filled: Vec<Row> = rows.into_iter().map(Option::unwrap_or_default).collect();
    let lines = filled
        .iter()
        .map(|cells| Line {
            text: cells
                .get("A")
                .map_or_else(String::new, |cell| cell.text.clone()),
            bold: cells.get("A").is_some_and(|cell| cell.bold),
        })
        .collect();
    let sheet_name = regex::Regex::new(r#"<sheet name="([^"]*)""#)
        .expect("the pattern")
        .captures(entries.get("xl/workbook.xml").map_or("", String::as_str))
        .map(|found| found[1].to_owned());
    let kept = world.kept_mut::<Kept>();
    kept.rows = filled;
    kept.lines = lines;
    kept.sheet_name = sheet_name;
}

/// The lines of the file read last.
pub fn lines_read(world: &WebWorld) -> &[Line] {
    world.kept::<Kept>().map_or(&[], |kept| &kept.lines)
}

/// The spreadsheet's rows read last, each its cells by column letter.
pub fn rows_read(world: &WebWorld) -> &[Row] {
    world.kept::<Kept>().map_or(&[], |kept| &kept.rows)
}

/// The name of the spreadsheet's worksheet read last.
pub fn sheet_name_read(world: &WebWorld) -> Option<&str> {
    world
        .kept::<Kept>()
        .and_then(|kept| kept.sheet_name.as_deref())
}
