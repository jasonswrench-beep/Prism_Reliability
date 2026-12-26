//! The Prism Reliability desktop app. The window asks for these commands; the crates do the work.
//!
//! The program takes one argument, a file to open: a data file, or a request saved as .json by another program (the
//! format of `prism_reliability_core::Request`). That is how another Prism tool can start it with coded data.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;
use std::sync::Mutex;

use prism_reliability_import::core::{self, analyze, apa, conventions, Coefficient, Measurement, Report, Request, Settings};
use prism_reliability_import::{self as import, Mapping, Table};
use serde::{Deserialize, Serialize};
use tauri::State;

/// What is open: a table still to be mapped, or a finished request from another program.
enum Open {
    Table(Table),
    Request(Request),
}

#[derive(Default)]
struct App(Mutex<Option<Open>>);

const PREVIEW_ROWS: usize = 8;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
enum Opened {
    Table { name: String, path: String, sheet: Option<String>, sheets: Vec<String>, columns: Vec<String>, rows: usize, preview: Vec<Vec<String>>, notes: Vec<String>, suggestion: Mapping },
    Request { name: String, sent_by: Option<String>, measurement: Measurement, coders: Vec<String>, units: usize, categories: Option<Vec<String>>, settings: Settings },
}

/// What the window asks to have computed. `mapping` is used for a table; a request brings its own columns, and only the
/// level, categories and settings here apply to it.
#[derive(Deserialize)]
struct Ask {
    mapping: Mapping,
}

#[derive(Serialize)]
struct Outcome {
    report: Report,
    /// The name and words of each disagreement's unit, in the order of the report's list.
    units: Vec<UnitWords>,
    conventions: Vec<Described>,
    paragraphs: Vec<Paragraph>,
}

#[derive(Serialize)]
struct UnitWords {
    id: String,
    text: Option<String>,
}

/// How a published convention describes a coefficient.
#[derive(Serialize)]
struct Described {
    coefficient: Coefficient,
    label: String,
    cite: String,
    citation: String,
}

/// The paragraph for each coefficient that can lead a write-up, with and without a convention's word for the value.
#[derive(Serialize)]
struct Paragraph {
    coefficient: Coefficient,
    plain: Result<String, String>,
    described: Result<String, String>,
}

fn open(path: &str, sheet: Option<&str>) -> Result<(Opened, Open), String> {
    let name = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let bytes = std::fs::read(path).map_err(|e| format!("\"{name}\" could not be opened. ({e})"))?;
    if name.to_lowercase().ends_with(".json") {
        let r: Request = serde_json::from_slice(&bytes).map_err(|e| format!("\"{name}\" is not coded data that Prism Reliability can read. ({e})"))?;
        let opened = Opened::Request { name, sent_by: r.sent_by.clone(), measurement: r.measurement, coders: r.coders.clone(), units: r.units.len(), categories: r.categories.clone(), settings: r.settings.clone() };
        return Ok((opened, Open::Request(r)));
    }
    let t = import::read(&name, &bytes, sheet)?;
    let opened = Opened::Table {
        name,
        path: path.into(),
        sheet: t.sheet.clone(),
        sheets: t.sheets.clone(),
        columns: t.columns.clone(),
        rows: t.rows.len(),
        preview: t.rows.iter().take(PREVIEW_ROWS).cloned().collect(),
        notes: t.notes.clone(),
        suggestion: import::suggest(&t),
    };
    Ok((opened, Open::Table(t)))
}

fn request(open: Option<&Open>, m: &Mapping) -> Result<Request, String> {
    match open.ok_or("Open a data file first.")? {
        Open::Table(t) => import::request(t, m),
        Open::Request(r) => Ok(Request { measurement: m.measurement, categories: m.categories.clone().or_else(|| r.categories.clone()), settings: m.settings.clone(), ..r.clone() }),
    }
}

fn compute(r: &Request) -> Result<Outcome, String> {
    let report = analyze(r)?;
    let mut described = Vec::new();
    let mut paragraphs = Vec::new();
    for v in &report.values {
        let c = conventions::default_for(v.coefficient);
        if let Some((c, band)) = c.as_ref().zip(v.value).and_then(|(c, x)| Some((c, c.describe(x)?))) {
            described.push(Described { coefficient: v.coefficient, label: band.label.clone(), cite: c.cite.clone(), citation: c.citation.clone() });
        }
        if v.coefficient != Coefficient::PercentAgreement {
            let write = |c| apa::paragraph(&report, &r.settings, v.coefficient, c);
            paragraphs.push(Paragraph { coefficient: v.coefficient, plain: write(None), described: write(c.as_ref()) });
        }
    }
    let units = report.disagreements.iter().map(|d| UnitWords { id: r.units[d.unit].id.clone(), text: r.units[d.unit].text.clone() }).collect();
    Ok(Outcome { report, units, conventions: described, paragraphs })
}

/// A lock left by a command that failed still holds usable data.
fn held<'a>(app: &'a State<'_, App>) -> std::sync::MutexGuard<'a, Option<Open>> {
    app.0.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command(async)]
fn open_file(path: String, sheet: Option<String>, app: State<'_, App>) -> Result<Opened, String> {
    let (opened, data) = open(&path, sheet.as_deref())?;
    *held(&app) = Some(data);
    Ok(opened)
}

/// The file named when the program was started.
#[tauri::command]
fn started_with() -> Option<String> {
    std::env::args_os().nth(1).map(|a| a.to_string_lossy().to_string()).filter(|a| !a.starts_with('-'))
}

#[tauri::command(async)]
fn found_categories(ask: Ask, app: State<'_, App>) -> Result<Vec<String>, String> {
    match held(&app).as_ref().ok_or("Open a data file first.")? {
        Open::Table(t) => import::categories(t, &ask.mapping),
        Open::Request(r) => Ok(core::categories(r)),
    }
}

/// Async, and without holding the data while it computes, so the window never freezes.
#[tauri::command(async)]
fn run(ask: Ask, app: State<'_, App>) -> Result<Outcome, String> {
    let r = request(held(&app).as_ref(), &ask.mapping)?;
    compute(&r)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(App::default())
        .invoke_handler(tauri::generate_handler![open_file, started_with, found_categories, run])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_from_another_program_opens_and_computes() {
        let path = std::env::temp_dir().join("prism-reliability-request-test.json");
        std::fs::write(&path, r#"{"format":1,"sent_by":"PrismQDA","measurement":"nominal","coders":["A","B"],"units":[{"id":"s1","text":"First","ratings":["x","x"]},{"id":"s2","text":"Second","ratings":["x","y"]},{"id":"s3","ratings":["y","y"]}],"settings":{"replications":100}}"#).unwrap();
        let (opened, data) = open(path.to_str().unwrap(), None).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(matches!(opened, Opened::Request { sent_by: Some(ref s), units: 3, .. } if s == "PrismQDA"));
        let Open::Request(r) = data else { panic!() };
        let o = compute(&r).unwrap();
        assert_eq!((o.units.len(), o.units[0].id.as_str(), o.units[0].text.as_deref()), (1, "s2", Some("Second")));
        // Kappa, pi and alpha each have a paragraph; percent agreement never leads one.
        assert_eq!(o.paragraphs.len(), 3);
        assert!(o.paragraphs.iter().all(|p| p.plain.is_ok() && p.described.as_ref().unwrap().contains("By the convention of")));
    }
}
