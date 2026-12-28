//! The Prism Reliability desktop app. The window asks for these commands; the crates do the work.
//!
//! The program takes one argument, a file to open: a data file, or a request saved as .json by another program (the
//! format of `prism_reliability_core::Request`), or a project. With `--from-stdin` it reads the request from its standard
//! input instead, so another Prism tool can hand over coded data without leaving participants' words in a file.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use prism_reliability_project::data::core::passages;
use prism_reliability_project::data::core::plan::{self, Needed, Plan};
use prism_reliability_project::data::core::{self, analyze, apa, conventions, Coefficient, Measurement, Report, Request, Settings};
use prism_reliability_project::data::{self as import, Mapping, Positions, Resolution, Table};
use prism_reliability_project::drift::Drift;
use prism_reliability_project::log::Log;
use prism_reliability_project::report::{self, Format};
use prism_reliability_project::{drift, log, on_screen, Details, PassageCheck, Project, Round, Source};
use serde::{Deserialize, Serialize};
use tauri::{Manager, State};

#[derive(Default)]
struct App {
    open: Mutex<Option<Source>>,
    project: Mutex<Project>,
    /// The list of units the planner draws a sample from, and where it came from.
    list: Mutex<Option<(String, Table)>>,
    /// A file named when the program was started, or opened from the Mac's Finder, until the window takes it.
    waiting: Mutex<Option<String>>,
}

const PREVIEW_ROWS: usize = 8;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
enum Opened {
    Table { name: String, path: String, sheet: Option<String>, sheets: Vec<String>, columns: Vec<String>, rows: usize, preview: Vec<Vec<String>>, notes: Vec<String>, suggestion: Mapping, positions: Positions, places: bool },
    Request { name: String, sent_by: Option<String>, measurement: Measurement, coders: Vec<String>, units: usize, categories: Option<Vec<String>>, several: bool, code: Option<String>, settings: Settings },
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
    /// Why percent agreement is high while a corrected coefficient is low.
    caution: Option<String>,
    /// The name and words of each disagreement's unit, in the order of the report's list.
    units: Vec<UnitWords>,
    conventions: Vec<Described>,
    paragraphs: Vec<Paragraph>,
    /// For each coefficient that could be tested against the minimum.
    tested: Vec<Tested>,
}

/// What the data holds when read as the window asks. The coders are listed even when the rest cannot be read yet.
#[derive(Serialize)]
struct Found {
    categories: Result<Vec<String>, String>,
    coders: Vec<String>,
}

#[derive(Serialize)]
struct UnitWords {
    id: String,
    text: Option<String>,
    /// The code the team agreed on, when the file already holds one.
    resolution: Resolution,
}

#[derive(Serialize)]
struct UnitList {
    name: String,
    path: String,
    sheet: Option<String>,
    sheets: Vec<String>,
    rows: usize,
    notes: Vec<String>,
}

/// How a published convention describes a coefficient.
#[derive(Serialize)]
struct Described {
    coefficient: Coefficient,
    label: String,
    cite: String,
    citation: String,
}

/// Whether a coefficient is above the minimum that was set.
#[derive(Serialize)]
struct Tested {
    coefficient: Coefficient,
    above: bool,
    result: String,
}

/// The paragraph for each coefficient that can lead a write-up, with and without a convention's word for the value.
#[derive(Serialize)]
struct Paragraph {
    coefficient: Coefficient,
    plain: Result<String, String>,
    described: Result<String, String>,
}

fn open(path: &str, sheet: Option<&str>) -> Result<(Opened, Source), String> {
    let name = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let bytes = std::fs::read(path).map_err(|e| format!("\"{name}\" could not be opened. ({e})"))?;
    if name.to_lowercase().ends_with(".json") {
        let request: Request = serde_json::from_slice(&bytes).map_err(|e| format!("\"{name}\" is not coded data that Prism Reliability can read. ({e})"))?;
        let source = Source::Request { name, request };
        return Ok((describe(&source, path), source));
    }
    let source = Source::Table { table: import::read(&name, &bytes, sheet)?, name };
    Ok((describe(&source, path), source))
}

/// Reads the request another program sends.
fn receive(from: impl Read) -> Result<(Opened, Source), String> {
    let request: Request = serde_json::from_reader(std::io::BufReader::new(from)).map_err(|e| format!("The data another program sent could not be read. ({e})"))?;
    let name = format!("Data from {}", request.sent_by.as_deref().unwrap_or("another program"));
    let source = Source::Request { name, request };
    Ok((describe(&source, ""), source))
}

/// What the window is told about open data. `path` lets it ask for another sheet of the same file.
fn describe(source: &Source, path: &str) -> Opened {
    match source {
        Source::Table { name, table: t } => Opened::Table {
            name: name.clone(),
            path: path.into(),
            sheet: t.sheet.clone(),
            sheets: if path.is_empty() { Vec::new() } else { t.sheets.clone() },
            columns: t.columns.clone(),
            rows: t.rows.len(),
            preview: t.rows.iter().take(PREVIEW_ROWS).cloned().collect(),
            notes: t.notes.clone(),
            suggestion: import::suggest(t),
            places: import::suggest_positions(t).is_some(),
            positions: import::suggest_positions(t).unwrap_or_else(Positions::unknown),
        },
        Source::Request { name, request: r } => {
            Opened::Request { name: name.clone(), sent_by: r.sent_by.clone(), measurement: r.measurement, coders: r.coders.clone(), units: r.units.len(), categories: r.categories.clone(), several: core::has_sets(r), code: r.code.clone(), settings: r.settings.clone() }
        }
    }
}

const NOTHING: &str = "Open a data file first.";

fn compute(r: &Request, held: &[Resolution]) -> Result<Outcome, String> {
    Ok(in_words(analyze(r)?, r, held))
}

/// The results with everything said about them. `held` is the agreed codes the data already has, by the unit's place.
fn in_words(report: Report, r: &Request, held: &[Resolution]) -> Outcome {
    let mut described = Vec::new();
    let mut paragraphs = Vec::new();
    for v in &report.values {
        let c = conventions::default_for(v.coefficient);
        if let Some((c, band)) = c.as_ref().zip(v.value).and_then(|(c, x)| Some((c, c.describe(x)?))) {
            described.push(Described { coefficient: v.coefficient, label: band.label.clone(), cite: c.cite.clone(), citation: c.citation.clone() });
        }
        if v.coefficient.can_lead() {
            let write = |c| apa::paragraph(&report, &r.settings, v.coefficient, c);
            paragraphs.push(Paragraph { coefficient: v.coefficient, plain: write(None), described: write(c.as_ref()) });
        }
    }
    let units = report.disagreements.iter().map(|d| UnitWords { id: r.units[d.unit].id.clone(), text: r.units[d.unit].text.clone(), resolution: held.get(d.unit).cloned().unwrap_or_default() }).collect();
    let tested = report.values.iter().filter_map(|v| v.against.as_ref().map(|a| Tested { coefficient: v.coefficient, above: a.above(r.settings.confidence), result: apa::tested(a) })).collect();
    Outcome { caution: report.caution(), report, units, conventions: described, paragraphs, tested }
}

/// A lock left by a command that failed still holds usable data.
fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command(async)]
fn open_file(path: String, sheet: Option<String>, app: State<'_, App>) -> Result<Opened, String> {
    let (opened, data) = open(&path, sheet.as_deref())?;
    *held(&app.open) = Some(data);
    Ok(opened)
}

/// The file waiting to be opened. The window asks when it starts and whenever it hears `file-waiting`.
#[tauri::command]
fn waiting(app: State<'_, App>) -> Option<String> {
    held(&app.waiting).take()
}

/// The file named when the program was started.
fn started_with() -> Option<String> {
    std::env::args_os().nth(1).map(|a| a.to_string_lossy().to_string()).filter(|a| !a.starts_with('-'))
}

/// The Mac's menu bar. Tauri's own Quit ends the program at once, so this one closes the window, which asks first about work
/// that is not saved.
#[cfg(target_os = "macos")]
fn mac_menu(app: &tauri::AppHandle) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let quit = MenuItemBuilder::with_id("quit", "Quit Prism Reliability").accelerator("Cmd+Q").build(app)?;
    let own = SubmenuBuilder::new(app, "Prism Reliability").about(None).separator().services().separator().hide().hide_others().show_all().separator().item(&quit).build()?;
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    let window = SubmenuBuilder::new(app, "Window").minimize().maximize().fullscreen().separator().close_window().build()?;
    MenuBuilder::new(app).items(&[&own, &edit, &window]).build()
}

/// A file opened from Finder, which a Mac sends as an event and not as an argument.
#[cfg(target_os = "macos")]
fn from_finder(app: &tauri::AppHandle, event: tauri::RunEvent) {
    use tauri::Emitter;
    if let tauri::RunEvent::Opened { urls } = event {
        if let Some(path) = urls.iter().find_map(|u| u.to_file_path().ok()) {
            *held(&app.state::<App>().waiting) = Some(path.to_string_lossy().to_string());
            let _ = app.emit("file-waiting", ());
        }
    }
}

/// The argument that says the data comes on standard input.
const FROM_STDIN: &str = "--from-stdin";

/// The data another program sent when it started this one. It can be read once.
#[tauri::command(async)]
fn received(app: State<'_, App>) -> Result<Option<Opened>, String> {
    static READ: AtomicBool = AtomicBool::new(false);
    if std::env::args_os().nth(1).is_none_or(|a| a != FROM_STDIN) || READ.swap(true, Ordering::SeqCst) {
        return Ok(None);
    }
    let (opened, data) = receive(std::io::stdin())?;
    *held(&app.open) = Some(data);
    Ok(Some(opened))
}

/// Writes down where this program is, in its own data folder, so the other Prism tools find it wherever it was installed.
fn leave_word(app: &tauri::App) -> std::io::Result<()> {
    let folder = app.path().app_local_data_dir().map_err(std::io::Error::other)?;
    let here = std::env::current_exe()?;
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("program.txt"), here.to_string_lossy().as_bytes())
}

#[tauri::command(async)]
fn found(ask: Ask, app: State<'_, App>) -> Result<Found, String> {
    match held(&app.open).as_ref().ok_or(NOTHING)? {
        Source::Table { table: t, .. } => Ok(Found { categories: import::categories(t, &ask.mapping), coders: import::coders(t, &ask.mapping) }),
        Source::Request { request: r, .. } => Ok(Found { categories: Ok(core::categories(&if ask.mapping.any_case { import::joined(r.clone()) } else { r.clone() })), coders: Vec::new() }),
    }
}

/// The open data read as the window asks. A copy, so nothing is held while it is computed and the window never freezes.
fn asked(app: &App, m: &Mapping) -> Result<(Request, Vec<Resolution>), String> {
    let open = held(&app.open);
    let source = open.as_ref().ok_or(NOTHING)?;
    Ok((source.request(m)?, source.resolutions(m)))
}

#[tauri::command(async)]
fn run(ask: Ask, app: State<'_, App>) -> Result<Outcome, String> {
    let (r, already) = asked(&app, &ask.mapping)?;
    compute(&r, &already)
}

/// Agreement along the open data, over a moving window of `size` units.
#[tauri::command(async)]
fn follow(ask: Ask, coefficient: Coefficient, size: usize, app: State<'_, App>) -> Result<Drift, String> {
    let (r, _) = asked(&app, &ask.mapping)?;
    let threshold = held(&app.project).threshold;
    drift::follow(&r, coefficient, size, threshold, on_screen)
}

/// What a file of passages holds when read as the window asks.
#[derive(Serialize)]
struct PassagesFound {
    coders: Vec<String>,
    documents: Result<Vec<DocumentFound>, String>,
}

#[derive(Serialize)]
struct DocumentFound {
    id: String,
    /// Where its last passage ends.
    end: f64,
    /// Its length, where the file says.
    length: Option<f64>,
}

#[tauri::command(async)]
fn passages_found(positions: Positions, app: State<'_, App>) -> Result<PassagesFound, String> {
    match held(&app.open).as_ref().ok_or(NOTHING)? {
        Source::Table { table: t, .. } => Ok(PassagesFound {
            coders: import::passage_coders(t, &positions),
            documents: import::documents(t, &positions).map(|all| all.into_iter().map(|(id, end, length)| DocumentFound { id, end, length }).collect()),
        }),
        Source::Request { .. } => Err(NOTHING.into()),
    }
}

/// Agreement on passages, with everything said about it.
#[derive(Serialize)]
struct PassageOutcome {
    report: passages::Report,
    /// Each difference's place as the file counts, and its words, in the order of the report's list.
    places: Vec<PlaceWords>,
    paragraph: Result<String, String>,
    reference: &'static str,
    /// The result of the test against the minimum, in the order of the report's values.
    tested: Vec<Option<TestedPassages>>,
}

#[derive(Serialize)]
struct PlaceWords {
    from: String,
    to: String,
    text: Option<String>,
}

#[derive(Serialize)]
struct TestedPassages {
    above: bool,
    result: String,
}

fn passages_in_words(report: passages::Report, r: &passages::Request, p: &Positions) -> PassageOutcome {
    let place = prism_reliability_project::place;
    let places = report
        .differences
        .iter()
        .map(|d| {
            let (from, to) = p.shown(d.start, d.end);
            PlaceWords { from: place(from), to: place(to), text: passages::words(&r.documents[d.document], d.start, d.end) }
        })
        .collect();
    let tested = report.values.iter().map(|v| v.against.as_ref().map(|a| TestedPassages { above: a.above(r.settings.confidence), result: apa::tested(a) })).collect();
    PassageOutcome { places, paragraph: passages::paragraph(&report, &r.settings), reference: passages::REFERENCE, tested, report }
}

#[tauri::command(async)]
fn run_passages(positions: Positions, app: State<'_, App>) -> Result<PassageOutcome, String> {
    let r = held(&app.open).as_ref().ok_or(NOTHING)?.passages(&positions)?;
    Ok(passages_in_words(passages::analyze(&r)?, &r, &positions))
}

/// Writes beside the file and then puts it in place, so a failure never leaves half a file where a whole one was.
fn write(path: &str, bytes: &[u8]) -> Result<(), String> {
    let beside = format!("{path}.part");
    std::fs::write(&beside, bytes).and_then(|()| std::fs::rename(&beside, path)).map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        format!("The file could not be saved. If it is open in another program, close it there and try again. ({e})")
    })
}

/// Saves every unit with its original ratings, the agreed code and the reason. `decided` is by the unit's place.
#[tauri::command(async)]
fn save_resolved(path: String, ask: Ask, decided: HashMap<usize, Resolution>, app: State<'_, App>) -> Result<(), String> {
    let open = held(&app.open);
    let source = open.as_ref().ok_or(NOTHING)?;
    let r = source.request(&ask.mapping)?;
    let table = if let Source::Table { table, .. } = source { Some((table, &ask.mapping)) } else { None };
    write(&path, &import::to_csv(&import::resolved(table, &r, &decided)?)?)
}

/// The open results as a round of the project.
#[derive(Deserialize)]
struct Keep {
    details: Details,
    mapping: Mapping,
    decided: BTreeMap<usize, Resolution>,
    lead: Coefficient,
    described: bool,
}

impl Keep {
    fn round(self, app: &App) -> Result<Round, String> {
        let source = held(&app.open).clone().ok_or(NOTHING)?;
        Round::new(self.details, source, self.mapping, self.decided, self.lead, self.described)
    }
}

/// The open check of passages, to keep in the project.
#[derive(Deserialize)]
struct KeepPassages {
    details: Details,
    positions: Positions,
}

impl KeepPassages {
    fn check(self, app: &App) -> Result<PassageCheck, String> {
        let source = held(&app.open).clone().ok_or(NOTHING)?;
        PassageCheck::new(self.details, source, self.positions)
    }
}

#[derive(Serialize)]
struct PassageView {
    #[serde(flatten)]
    details: Details,
    file: String,
    coders: Vec<String>,
    documents: usize,
    confidence: f64,
    values: Vec<passages::Value>,
}

#[derive(Serialize)]
struct RoundView {
    #[serde(flatten)]
    details: Details,
    file: String,
    coders: Vec<String>,
    units: usize,
}

/// The project as the window shows it. The log is `None` until there is a round.
#[derive(Serialize)]
struct ProjectView {
    threshold: Option<f64>,
    rounds: Vec<RoundView>,
    passages: Vec<PassageView>,
    log: Option<Log>,
}

fn view(p: &Project, coefficient: Option<Coefficient>) -> ProjectView {
    let rounds = p.rounds.iter().map(|r| RoundView { details: r.details.clone(), file: r.source.name().into(), coders: r.report.coders.clone(), units: r.report.units }).collect();
    let passages = p.passages.iter().map(|c| PassageView { details: c.details.clone(), file: c.source.name().into(), coders: c.report.coders.clone(), documents: c.report.compared, confidence: c.positions.settings.confidence, values: c.report.values.clone() }).collect();
    ProjectView { threshold: p.threshold, rounds, passages, log: log::log(p, coefficient, on_screen) }
}

#[tauri::command(async)]
fn project(coefficient: Option<Coefficient>, app: State<'_, App>) -> ProjectView {
    view(&held(&app.project), coefficient)
}

/// Adds the open results to the project, or puts them in the place of the round `replace`. Gives the round's place.
#[tauri::command(async)]
fn keep_round(keep: Keep, replace: Option<usize>, app: State<'_, App>) -> Result<usize, String> {
    let round = keep.round(&app)?;
    let mut p = held(&app.project);
    match replace {
        Some(i) => *p.rounds.get_mut(i).ok_or(GONE)? = round,
        None => p.rounds.push(round),
    }
    Ok(replace.unwrap_or(p.rounds.len() - 1))
}

/// Adds the open check of passages to the project, or puts it in the place of the check `replace`. Gives its place.
#[tauri::command(async)]
fn keep_passages(keep: KeepPassages, replace: Option<usize>, app: State<'_, App>) -> Result<usize, String> {
    let check = keep.check(&app)?;
    let mut p = held(&app.project);
    match replace {
        Some(i) => *p.passages.get_mut(i).ok_or(GONE)? = check,
        None => p.passages.push(check),
    }
    Ok(replace.unwrap_or(p.passages.len() - 1))
}

const GONE: &str = "That round is no longer in the project.";

/// What can be changed about a project's rounds without their data.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
enum Change {
    Details { round: usize, details: Details },
    Remove { round: usize },
    /// One place earlier.
    Earlier { round: usize },
    Threshold { value: Option<f64> },
    PassageDetails { check: usize, details: Details },
    RemovePassages { check: usize },
}

fn apply(p: &mut Project, change: Change) -> Result<(), String> {
    match change {
        Change::Details { round, details } => p.rounds.get_mut(round).ok_or(GONE)?.details = details,
        Change::Remove { round } if round < p.rounds.len() => drop(p.rounds.remove(round)),
        Change::Earlier { round } if (1..p.rounds.len()).contains(&round) => p.rounds.swap(round, round - 1),
        Change::PassageDetails { check, details } => p.passages.get_mut(check).ok_or(GONE)?.details = details,
        Change::RemovePassages { check } if check < p.passages.len() => drop(p.passages.remove(check)),
        Change::Remove { .. } | Change::Earlier { .. } | Change::RemovePassages { .. } => return Err(GONE.into()),
        Change::Threshold { value } => {
            if value.is_some_and(|v| !(-1.0..=1.0).contains(&v)) {
                return Err("The threshold must be a number from -1 to 1.".into());
            }
            p.threshold = value;
        }
    }
    Ok(())
}

#[tauri::command(async)]
fn change_project(change: Change, app: State<'_, App>) -> Result<(), String> {
    apply(&mut held(&app.project), change)
}

#[derive(Serialize)]
struct OpenedRound {
    file: Opened,
    mapping: Mapping,
    outcome: Outcome,
    decided: BTreeMap<usize, Resolution>,
    lead: Coefficient,
    described: bool,
}

/// Opens a round's own copy of its data, with the results it was kept with.
#[tauri::command(async)]
fn open_round(round: usize, app: State<'_, App>) -> Result<OpenedRound, String> {
    let r = held(&app.project).rounds.get(round).ok_or(GONE)?.clone();
    let outcome = in_words(r.report.clone(), &r.request()?, &r.source.resolutions(&r.mapping));
    let file = describe(&r.source, "");
    *held(&app.open) = Some(r.source);
    Ok(OpenedRound { file, mapping: r.mapping, outcome, decided: r.decided, lead: r.lead, described: r.described })
}

#[derive(Serialize)]
struct OpenedPassages {
    file: Opened,
    positions: Positions,
    outcome: PassageOutcome,
}

#[tauri::command(async)]
fn open_passages(check: usize, app: State<'_, App>) -> Result<OpenedPassages, String> {
    let c = held(&app.project).passages.get(check).ok_or(GONE)?.clone();
    let outcome = passages_in_words(c.report.clone(), &c.request()?, &c.positions);
    let file = describe(&c.source, "");
    *held(&app.open) = Some(c.source);
    Ok(OpenedPassages { file, positions: c.positions, outcome })
}

#[tauri::command(async)]
fn open_project(path: String, app: State<'_, App>) -> Result<(), String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("The project could not be opened. ({e})"))?;
    let p = Project::read(&bytes)?;
    *held(&app.project) = p;
    Ok(())
}

#[tauri::command(async)]
fn save_project(path: String, app: State<'_, App>) -> Result<(), String> {
    let bytes = held(&app.project).write()?;
    write(&path, &bytes)
}

#[derive(Deserialize)]
struct Wanted {
    plan: report::Plan,
    /// The rounds to report on, by place.
    rounds: Vec<usize>,
    /// The open results as well, when they are not kept as a round.
    open: Option<Keep>,
    /// The checks of passages, by place, and the open one when it is not kept.
    #[serde(default)]
    passages: Vec<usize>,
    #[serde(default)]
    open_passages: Option<KeepPassages>,
}

fn reported(w: Wanted, format: Format, app: &App) -> Result<Vec<u8>, String> {
    let mut p = {
        let all = held(&app.project);
        let rounds = w.rounds.iter().map(|&i| all.rounds.get(i).cloned().ok_or(GONE)).collect::<Result<_, _>>()?;
        let passages = w.passages.iter().map(|&i| all.passages.get(i).cloned().ok_or(GONE)).collect::<Result<_, _>>()?;
        Project { rounds, passages, threshold: all.threshold, ..Project::default() }
    };
    if let Some(open) = w.open {
        p.rounds.push(open.round(app)?);
    }
    if let Some(open) = w.open_passages {
        p.passages.push(open.check(app)?);
    }
    report::write(&p, &w.plan, format)
}

/// The report as a web page, to look at before saving.
#[tauri::command(async)]
fn preview_report(wanted: Wanted, app: State<'_, App>) -> Result<String, String> {
    String::from_utf8(reported(wanted, Format::Html, &app)?).map_err(|e| e.to_string())
}

#[tauri::command(async)]
fn save_report(path: String, wanted: Wanted, format: Format, app: State<'_, App>) -> Result<(), String> {
    write(&path, &reported(wanted, format, &app)?)
}

#[tauri::command]
fn units_needed(plan: Plan) -> Result<Needed, String> {
    plan::units_needed(&plan)
}

#[tauri::command(async)]
fn open_list(path: String, sheet: Option<String>, app: State<'_, App>) -> Result<UnitList, String> {
    let name = Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let bytes = std::fs::read(&path).map_err(|e| format!("\"{name}\" could not be opened. ({e})"))?;
    let t = import::read(&name, &bytes, sheet.as_deref())?;
    let list = UnitList { name, path: path.clone(), sheet: t.sheet.clone(), sheets: t.sheets.clone(), rows: t.rows.len(), notes: t.notes.clone() };
    *held(&app.list) = Some((path, t));
    Ok(list)
}

fn sample(from: Option<&(String, Table)>, path: &str, size: usize, seed: u64) -> Result<(), String> {
    let (source, t) = from.ok_or("Choose a list of units first.")?;
    let same = |a: &str, b: &str| std::fs::canonicalize(a).ok().is_some_and(|a| Some(a) == std::fs::canonicalize(b).ok());
    if same(source, path) {
        return Err("That is the full list. Save the sample under another name, so the list is kept.".into());
    }
    let rows = plan::sample(t.rows.len(), size, seed)?.into_iter().map(|i| t.rows[i].clone()).collect();
    write(path, &import::to_csv(&Table { columns: t.columns.clone(), rows, ..Table::default() })?)
}

/// Saves `size` rows of the list, drawn at random, in the list's order.
#[tauri::command(async)]
fn save_sample(path: String, size: usize, seed: u64, app: State<'_, App>) -> Result<(), String> {
    sample(held(&app.list).as_ref(), &path, size, seed)
}

fn main() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(mac_menu).on_menu_event(|app, e| {
        if e.id() == "quit" {
            match app.get_webview_window("main") {
                Some(w) => drop(w.close()),
                None => app.exit(0),
            }
        }
    });
    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(App { waiting: Mutex::new(started_with()), ..App::default() })
        .setup(|app| {
            // Without it, the other tools still look where the installer puts the program.
            let _ = leave_word(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![open_file, waiting, received, found, run, follow, passages_found, run_passages, keep_passages, open_passages, save_resolved, project, keep_round, change_project, open_round, open_project, save_project, preview_report, save_report, units_needed, open_list, save_sample])
        .build(tauri::generate_context!())
        .expect("the window could not be opened")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            from_finder(_app, _event);
        });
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
        let Source::Request { request: r, .. } = data else { panic!() };
        let o = compute(&r, &[]).unwrap();
        assert_eq!((o.units.len(), o.units[0].id.as_str(), o.units[0].text.as_deref()), (1, "s2", Some("Second")));
        // Kappa, pi, alpha and AC1 each have a paragraph; percent agreement never leads one.
        assert_eq!(o.paragraphs.len(), 4);
        assert!(o.paragraphs.iter().all(|p| p.plain.is_ok() && p.described.as_ref().unwrap().contains("By the convention of")));
    }

    #[test]
    fn data_sent_on_standard_input_opens() {
        let (opened, data) = receive(&br#"{"format":1,"sent_by":"PrismStatistics","measurement":"ordinal","coders":["A","B"],"models":["B"],"units":[{"id":"1","ratings":[1,2]}]}"#[..]).unwrap();
        assert!(matches!(opened, Opened::Request { ref name, units: 1, .. } if name == "Data from PrismStatistics"));
        assert!(matches!(data, Source::Request { ref request, .. } if request.models == ["B"]));
        assert!(receive(&b""[..]).err().unwrap().starts_with("The data another program sent could not be read."));
    }

    #[test]
    fn rounds_are_kept_changed_and_opened_again() {
        let app = App::default();
        let t = import::read("r.csv", b"unit,Ada,Ben\n1,a,a\n2,b,a\n3,b,b\n4,a,a\n", None).unwrap();
        let keep = |name: &str| Keep { details: Details { name: name.into(), ..Details::default() }, mapping: Mapping { settings: Settings { replications: 50, ..Settings::default() }, ..import::suggest(&t) }, decided: BTreeMap::new(), lead: Coefficient::CohenKappa, described: false };
        assert_eq!(keep("One").round(&app).unwrap_err(), NOTHING);
        *held(&app.open) = Some(Source::Table { name: "r.csv".into(), table: t.clone() });
        let rounds = ["One", "Two"].map(|n| keep(n).round(&app).unwrap());
        held(&app.project).rounds.extend(rounds);
        let names = |p: &Project| p.rounds.iter().map(|r| r.details.name.clone()).collect::<Vec<_>>();
        let mut p = held(&app.project);
        apply(&mut p, Change::Earlier { round: 1 }).unwrap();
        assert_eq!(names(&p), ["Two", "One"]);
        assert!(apply(&mut p, Change::Earlier { round: 0 }).is_err() && apply(&mut p, Change::Remove { round: 2 }).is_err());
        assert!(apply(&mut p, Change::Threshold { value: Some(7.0) }).is_err());
        apply(&mut p, Change::Threshold { value: Some(0.8) }).unwrap();
        let v = view(&p, None);
        assert!(v.log.unwrap().rows[0].below && v.rounds[0].file == "r.csv");
        // A round kept in a file has no path to read another sheet from.
        assert!(matches!(describe(&p.rounds[0].source, ""), Opened::Table { ref path, .. } if path.is_empty()));
        drop(p);
        let plan = report::Plan { title: "T".into(), opening: String::new(), date: "2026-12-26".into(), parts: report::Parts { write_up: true, ..Default::default() }, window: 30, follow: None };
        let html = String::from_utf8(reported(Wanted { plan, rounds: vec![1], open: Some(keep("Open data")), passages: Vec::new(), open_passages: None }, Format::Html, &app).unwrap()).unwrap();
        assert!(html.contains("<h2>One</h2>") && html.contains("<h2>Open data</h2>") && !html.contains("<h2>Two</h2>"));
    }

    #[test]
    fn passages_open_compare_and_report() {
        let app = App::default();
        let t = import::read("p.csv", b"coder,code,start,end,text\nAda,x,1,5,Hello\nBen,x,3,5,llo\nBen,y,8,9,ab\n", None).unwrap();
        let source = Source::Table { name: "p.csv".into(), table: t };
        let Opened::Table { places: true, mut positions, .. } = describe(&source, "") else { panic!() };
        positions.end_included = true;
        *held(&app.open) = Some(source);
        let r = held(&app.open).as_ref().unwrap().passages(&positions).unwrap();
        let o = passages_in_words(passages::analyze(&r).unwrap(), &r, &positions);
        assert_eq!((o.places[0].from.as_str(), o.places[0].to.as_str(), o.places[0].text.as_deref()), ("1", "2", Some("He")));
        assert!(o.paragraph.unwrap().starts_with("Two coders each marked passages in one document"));
        let keep = |name: &str| KeepPassages { details: Details { name: name.into(), ..Details::default() }, positions: positions.clone() };
        let check = keep("Kept").check(&app).unwrap();
        held(&app.project).passages.push(check);
        let plan = report::Plan { title: "T".into(), opening: String::new(), date: "2026-12-26".into(), parts: report::Parts { write_up: true, ..Default::default() }, window: 30, follow: None };
        let html = String::from_utf8(reported(Wanted { plan, rounds: Vec::new(), open: None, passages: vec![0], open_passages: Some(keep("Open now")) }, Format::Html, &app).unwrap()).unwrap();
        assert!(html.contains("<h2>Kept</h2>") && html.contains("<h2>Open now</h2>"));
        let mut p = held(&app.project);
        assert_eq!(view(&p, None).passages[0].documents, 1);
        assert!(apply(&mut p, Change::RemovePassages { check: 1 }).is_err());
        apply(&mut p, Change::RemovePassages { check: 0 }).unwrap();
        assert!(p.passages.is_empty());
    }

    #[test]
    fn a_sample_is_saved_without_touching_the_list() {
        let dir = std::env::temp_dir().join("prism-reliability-sample-test");
        std::fs::create_dir_all(&dir).unwrap();
        let at = |n: &str| dir.join(n).to_str().unwrap().to_string();
        std::fs::write(at("list.csv"), "id,text\n1,a\n2,b\n3,c\n4,d\n").unwrap();
        let t = import::read("list.csv", &std::fs::read(at("list.csv")).unwrap(), None).unwrap();
        let list = (at("list.csv"), t);
        assert!(sample(Some(&list), &at("list.csv"), 2, 1).unwrap_err().contains("another name"));
        assert!(sample(Some(&list), &at("s.csv"), 5, 1).unwrap_err().contains("The list has 4"));
        sample(Some(&list), &at("s.csv"), 2, 1).unwrap();
        let s = import::read("s.csv", &std::fs::read(at("s.csv")).unwrap(), None).unwrap();
        assert_eq!((s.columns, s.rows.len()), (vec!["id".to_string(), "text".into()], 2));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
