//! A file as rows of text cells under column names.

use std::io::Cursor;

use calamine::{Data, Reader, SheetVisible, Xlsx};
use serde::{Deserialize, Serialize};

/// The largest file read, and the most a workbook may unpack to. A small workbook can claim to hold gigabytes.
const MAX_FILE: usize = 200 << 20;
const MAX_UNPACKED: u64 = 1 << 30;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Table {
    pub columns: Vec<String>,
    /// Every row has one cell per column. An empty string is an empty cell.
    pub rows: Vec<Vec<String>>,
    /// For a workbook, the sheet read and all its visible sheets.
    pub sheet: Option<String>,
    pub sheets: Vec<String>,
    /// What the user should know about how the file was read.
    pub notes: Vec<String>,
}

/// Reads a file by its name's ending. `sheet` picks a sheet of a workbook; the first visible one otherwise.
pub fn read(name: &str, bytes: &[u8], sheet: Option<&str>) -> Result<Table, String> {
    if bytes.len() > MAX_FILE {
        return Err("This file is larger than 200 MB, which is more than Prism Reliability reads.".into());
    }
    let ending = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    match ending.as_str() {
        "csv" | "tsv" | "txt" => text(bytes, ending == "tsv").map(noted),
        "xlsx" | "xlsm" => workbook(bytes, sheet).map(noted),
        "xls" => Err("This is an older Excel file (.xls). Open it in Excel, save it as .xlsx, and open that.".into()),
        _ => Err("Prism Reliability opens .csv, .tsv, .txt and .xlsx files.".into()),
    }
}

fn noted(mut t: Table) -> Table {
    if crate::prismqda::is_export(&t) {
        t.notes.extend(crate::prismqda::notes(&t));
    }
    t
}

/// The table as a CSV file that Excel also reads as UTF-8.
pub fn to_csv(t: &Table) -> Result<Vec<u8>, String> {
    let mut w = csv::Writer::from_writer("\u{feff}".as_bytes().to_vec());
    std::iter::once(&t.columns).chain(&t.rows).try_for_each(|r| w.write_record(r)).map_err(|e| e.to_string())?;
    w.into_inner().map_err(|e| e.to_string())
}

fn text(bytes: &[u8], tabs: bool) -> Result<Table, String> {
    let mut notes = Vec::new();
    let decoded = match encoding_rs::Encoding::for_bom(bytes) {
        Some((e, _)) => e.decode(bytes).0,
        None if bytes.contains(&0) => return Err("This is not a text file. It may be a workbook or a document with the wrong ending.".into()),
        None => match std::str::from_utf8(bytes) {
            Ok(s) => s.into(),
            Err(_) => {
                notes.push("The file is not UTF-8 text, so it was read as Windows-1252 (Western European). Check that accented letters look right.".into());
                encoding_rs::WINDOWS_1252.decode(bytes).0
            }
        },
    };
    let delimiter = if tabs { b'\t' } else { delimiter(&decoded) };
    let rows = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(decoded.as_bytes())
        .records()
        .map(|r| r.map(|r| r.iter().map(|c| c.trim().to_string()).collect()).map_err(|e| format!("The file could not be read as rows and columns. ({e})")))
        .collect::<Result<Vec<Vec<String>>, String>>()?;
    build(rows, notes)
}

/// Comma, semicolon or tab: whichever divides the first line with any text most, outside quotation marks.
fn delimiter(s: &str) -> u8 {
    let line = s.lines().find(|l| !l.trim().is_empty()).unwrap_or_default();
    let count = |d: char| {
        let mut quoted = false;
        line.chars().filter(|c| { if *c == '"' { quoted = !quoted } !quoted && *c == d }).count()
    };
    (*b",;\t").into_iter().rev().max_by_key(|d| count(char::from(*d))).unwrap_or(b',')
}

fn workbook(bytes: &[u8], sheet: Option<&str>) -> Result<Table, String> {
    if let Ok(mut z) = zip::ZipArchive::new(Cursor::new(bytes)) {
        let total = (0..z.len()).filter_map(|i| z.by_index_raw(i).ok().map(|f| f.size())).fold(0u64, u64::saturating_add);
        if total > MAX_UNPACKED {
            return Err("This workbook unpacks to more than 1 GB, which is more than Prism Reliability reads. It may be damaged.".into());
        }
    }
    let mut wb: Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes)).map_err(|e| format!("The workbook could not be opened. It may be damaged or password protected. ({e})"))?;
    let sheets: Vec<String> = wb.sheets_metadata().iter().filter(|m| m.visible == SheetVisible::Visible).map(|m| m.name.clone()).collect();
    let chosen = match sheet {
        Some(s) => sheets.iter().find(|n| *n == s).ok_or_else(|| format!("The workbook has no sheet named \"{s}\"."))?,
        None => sheets.first().ok_or("The workbook has no visible sheets.")?,
    }
    .clone();
    let range = wb.worksheet_range(&chosen).map_err(|e| format!("The sheet \"{chosen}\" could not be read. ({e})"))?;
    let mut errors = 0;
    let rows = range
        .rows()
        .map(|row| {
            row.iter()
                .map(|c| match c {
                    Data::Empty => String::new(),
                    Data::Error(_) => {
                        errors += 1;
                        String::new()
                    }
                    Data::Float(x) => format!("{x}"),
                    Data::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
                    other => other.to_string().trim().to_string(),
                })
                .collect()
        })
        .collect();
    let mut notes = Vec::new();
    if errors > 0 {
        notes.push(format!("{errors} cells held a formula error and were read as empty."));
    }
    Ok(Table { sheet: Some(chosen), sheets, ..build(rows, notes)? })
}

/// The first row with any text names the columns; empty rows are left out.
fn build(rows: Vec<Vec<String>>, mut notes: Vec<String>) -> Result<Table, String> {
    let mut rows = rows.into_iter().filter(|r| r.iter().any(|c| !c.is_empty()));
    let mut columns = rows.next().ok_or("There is nothing in this file.")?;
    let mut rows: Vec<Vec<String>> = rows.collect();
    if rows.is_empty() {
        return Err("The file has column names but no rows under them.".into());
    }
    let width = rows.iter().map(Vec::len).max().unwrap_or(0).max(columns.len());
    let uneven = rows.iter().filter(|r| r.len() != columns.len()).count();
    if uneven > 0 {
        notes.push(format!("{uneven} rows had more or fewer cells than there are column names. Missing cells were read as empty."));
    }
    columns.resize(width, String::new());
    rows.iter_mut().for_each(|r| r.resize(width, String::new()));
    // Columns with neither a name nor any data are the edge of a spreadsheet's used area.
    let keep: Vec<bool> = (0..width).map(|j| !columns[j].is_empty() || rows.iter().any(|r| !r[j].is_empty())).collect();
    let kept = |r: Vec<String>| -> Vec<String> { r.into_iter().zip(&keep).filter(|(_, k)| **k).map(|(c, _)| c).collect() };
    let columns = kept(columns).into_iter().enumerate().map(|(j, c)| if c.is_empty() { format!("Column {}", j + 1) } else { c }).collect();
    Ok(Table { columns, rows: rows.into_iter().map(kept).collect(), notes, ..Table::default() })
}
