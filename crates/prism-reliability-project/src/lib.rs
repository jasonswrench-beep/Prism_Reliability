//! A project: rounds of coding, each with a copy of its data, its settings and its results.
//!
//! [`Project`] reads and writes as one JSON file. [`log`] sets the rounds side by side, [`drift`] follows agreement
//! along one round, and [`report`] turns rounds into a Word, PDF, web, CSV or JSON file.

pub mod chart;
mod docx;
pub mod drift;
mod html;
pub mod log;
mod pdf;
pub mod report;

use std::collections::BTreeMap;

use prism_reliability_core::{analyze, Coefficient, Report, Request};
use prism_reliability_import::{self as import, Mapping, Resolution, Table};
use serde::{Deserialize, Serialize};

pub use prism_reliability_import as data;

/// The version of [`Project`] as JSON. Raised when a change would break a program that reads it.
pub const FORMAT: u32 = 1;
/// What marks a file as a project.
const KIND: &str = "prism-reliability-project";
/// The ending of a project file.
pub const ENDING: &str = "prismrel";

/// Coded data as it was opened: a table still to be mapped, or a finished request from another program.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Table { name: String, table: Table },
    Request { name: String, request: Request },
}

impl Source {
    /// The name of the file it came from.
    pub fn name(&self) -> &str {
        match self {
            Source::Table { name, .. } | Source::Request { name, .. } => name,
        }
    }

    pub fn request(&self, m: &Mapping) -> Result<Request, String> {
        match self {
            Source::Table { table, .. } => import::request(table, m),
            // A request brings its own columns, so only the level, categories, code and settings apply to it.
            Source::Request { request: r, .. } => {
                Ok(Request { measurement: m.measurement, categories: m.categories.clone().or_else(|| r.categories.clone()), code: m.several.as_ref().and_then(|s| s.code.clone()), settings: m.settings.clone(), ..r.clone() })
            }
        }
    }

    /// The agreed codes the data itself holds, by the unit's place.
    pub fn resolutions(&self, m: &Mapping) -> Vec<Resolution> {
        match self {
            Source::Table { table, .. } => import::resolutions(table, m),
            Source::Request { .. } => Vec::new(),
        }
    }

    /// The compared coders who are AI models, where the data says so.
    fn models(&self, coders: &[String]) -> Vec<String> {
        let all = match self {
            Source::Table { table, .. } => import::models(table),
            Source::Request { request, .. } => request.models.clone(),
        };
        all.into_iter().filter(|m| coders.contains(m)).collect()
    }
}

/// What the team says about a round.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Details {
    pub name: String,
    /// The day it was coded, as 2026-12-26, or empty.
    #[serde(default)]
    pub date: String,
    /// The version of the codebook the coders used.
    #[serde(default)]
    pub codebook: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub details: Details,
    pub source: Source,
    pub mapping: Mapping,
    /// The codes the team agreed on, by the unit's place, where they are not in the data itself.
    #[serde(default)]
    pub decided: BTreeMap<usize, Resolution>,
    /// The coefficient that leads the write-up, and whether a convention describes it in words.
    pub lead: Coefficient,
    pub described: bool,
    pub report: Report,
}

impl Round {
    pub fn new(details: Details, source: Source, mapping: Mapping, decided: BTreeMap<usize, Resolution>, lead: Coefficient, described: bool) -> Result<Round, String> {
        let report = analyze(&source.request(&mapping)?)?;
        Ok(Round { details, source, mapping, decided, lead, described, report })
    }

    pub fn request(&self) -> Result<Request, String> {
        self.source.request(&self.mapping)
    }

    /// The agreed code of a unit, from what the team entered or from the data.
    pub fn resolution(&self, unit: usize) -> Resolution {
        self.decided.get(&unit).cloned().or_else(|| self.source.resolutions(&self.mapping).get(unit).cloned()).unwrap_or_default()
    }

    /// Whether the parts belong together. A file changed by hand could point outside its own data.
    fn check(&self) -> Result<(), String> {
        let broken = || format!("The round \"{}\" in this project is damaged.", self.details.name);
        if let Source::Table { table: t, .. } = &self.source {
            // Reading the rows checks the columns that were chosen.
            let theirs = !matches!(self.mapping.layout, import::Layout::PrismQda { .. }) || import::is_prismqda(t);
            if !theirs || t.rows.iter().any(|r| r.len() != t.columns.len()) {
                return Err(broken());
            }
        }
        let r = &self.report;
        let request = self.request().map_err(|_| broken())?;
        let coders = r.coders.len();
        let sound = r.units == request.units.len()
            && r.coders == request.coders
            && r.values.iter().any(|v| v.coefficient == self.lead)
            && r.disagreements.iter().all(|d| d.unit < r.units && d.ratings.len() == coders && d.ratings.iter().flatten().all(|&c| c < r.categories.len()))
            && r.by_category.iter().all(|c| c.category < r.codes.len())
            && r.pairs.iter().all(|p| p.first < coders && p.second < coders && p.confusion.len() <= r.categories.len() && p.confusion.iter().all(|row| row.len() == p.confusion.len()))
            && r.warning.as_ref().is_none_or(|w| w.largest_category < r.categories.len());
        if sound { Ok(()) } else { Err(broken()) }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub kind: String,
    pub format: u32,
    /// The version of this program that saved it.
    pub version: String,
    /// Values below this are flagged. The team sets it; there is none until then.
    #[serde(default)]
    pub threshold: Option<f64>,
    pub rounds: Vec<Round>,
}

impl Default for Project {
    fn default() -> Self {
        Project { kind: KIND.into(), format: FORMAT, version: env!("CARGO_PKG_VERSION").into(), threshold: None, rounds: Vec::new() }
    }
}

impl Project {
    pub fn read(bytes: &[u8]) -> Result<Project, String> {
        #[derive(Deserialize)]
        struct Mark {
            kind: String,
            format: u32,
        }
        let mark: Mark = serde_json::from_slice(bytes).map_err(|_| "This is not a Prism Reliability project, or it is damaged.")?;
        if mark.kind != KIND {
            return Err("This is not a Prism Reliability project.".into());
        }
        if mark.format != FORMAT {
            return Err(format!("This project is in format {}, and this version reads format {FORMAT}. A newer version of Prism Reliability may have saved it.", mark.format));
        }
        let p: Project = serde_json::from_slice(bytes).map_err(|e| format!("This project is damaged and could not be read. ({e})"))?;
        p.rounds.iter().try_for_each(Round::check)?;
        Ok(p)
    }

    pub fn write(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(&Project { version: env!("CARGO_PKG_VERSION").into(), ..self.clone() }).map_err(|e| e.to_string())
    }
}

/// How a number is written: with a zero before the point on screen, and without one in an APA table.
pub type Style = fn(f64) -> String;

pub fn on_screen(x: f64) -> String {
    let s = format!("{x:.3}");
    if s == "-0.000" { "0.000".into() } else { s.replace('-', "−") }
}

pub fn in_print(x: f64) -> String {
    prism_reliability_core::apa::fixed(x, 3)
}

pub(crate) fn percent(x: f64) -> String {
    format!("{:.1}%", x * 100.0)
}

/// `1 unit`, `2 units`.
pub(crate) fn plural(n: usize, one: &str) -> String {
    let digits = n.to_string();
    let commas: String = digits.chars().enumerate().flat_map(|(i, d)| ((i > 0 && (digits.len() - i).is_multiple_of(3)).then_some(',')).into_iter().chain([d])).collect();
    format!("{commas} {one}{}", if n == 1 { "" } else { "s" })
}
