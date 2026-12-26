//! The codes a team agrees on where coders differed. The original ratings are never changed: the agreed code and the
//! reason go in two columns beside them, so one file holds the whole record and opens again where the team left off.

use std::collections::{HashMap, HashSet};

use prism_reliability_core::{analyze, Rating, Request, Settings};
use serde::{Deserialize, Serialize};

use crate::{Layout, Mapping, Table};

/// The names of the two columns.
pub const AGREED: &str = "Agreed code";
pub const REASON: &str = "Reason for agreed code";

/// An empty string where nothing was entered.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Resolution {
    pub code: String,
    pub reason: String,
}

/// What the file already holds for each unit. Only a file with one row per unit has room for it.
pub fn resolutions(t: &Table, m: &Mapping) -> Vec<Resolution> {
    if !matches!(m.layout, Layout::Matrix { .. }) {
        return Vec::new();
    }
    let cell = |row: &[String], j: Option<usize>| j.map(|j| row[j].clone()).unwrap_or_default();
    t.rows.iter().map(|row| Resolution { code: cell(row, m.agreed), reason: cell(row, m.reason) }).collect()
}

/// One row per unit with its original ratings, the agreed code and the reason. A file that already has one row per unit
/// keeps all its columns. `decided` holds what the user entered, by the unit's place, and wins over what the file held.
/// Units where every rating is the same have that rating as their agreed code; units with fewer than two ratings have
/// none.
pub fn resolved(source: Option<(&Table, &Mapping)>, r: &Request, decided: &HashMap<usize, Resolution>) -> Result<Table, String> {
    if r.code.is_some() {
        return Err("Agreed codes are saved for whole units. Compare the codes as a set first.".into());
    }
    let sets = || r.units.iter().flat_map(|u| u.ratings.iter().flatten()).filter(|x| matches!(x, Rating::Set(_)));
    if let Some(c) = sets().flat_map(Rating::codes).find(|c| c.contains(';')) {
        return Err(format!("The code \"{c}\" has a semicolon in its name, which the saved file uses between codes. Rename it first."));
    }
    let report = analyze(&Request { settings: Settings { replications: 0, ..r.settings.clone() }, ..r.clone() })?;
    let differ: HashSet<usize> = report.disagreements.iter().map(|d| d.unit).collect();
    let held = source.map(|(t, m)| resolutions(t, m)).unwrap_or_default();
    let mut out = match source {
        Some((t, m)) if matches!(m.layout, Layout::Matrix { .. }) => {
            let keep: Vec<usize> = (0..t.columns.len()).filter(|&j| Some(j) != m.agreed && Some(j) != m.reason).collect();
            let kept = |row: &[String]| -> Vec<String> { keep.iter().map(|&j| row[j].clone()).collect() };
            Table { columns: kept(&t.columns), rows: t.rows.iter().map(|row| kept(row)).collect(), ..Table::default() }
        }
        _ => {
            let words = r.units.iter().any(|u| u.text.is_some());
            let columns = std::iter::once("Unit".to_string()).chain(words.then(|| "Text".into())).chain(r.coders.iter().cloned()).collect();
            let row = |u: &prism_reliability_core::Unit| {
                let ratings = u.ratings.iter().map(|x| x.as_ref().map(|x| x.label()).unwrap_or_default());
                std::iter::once(u.id.clone()).chain(words.then(|| u.text.clone().unwrap_or_default())).chain(ratings).collect()
            };
            Table { columns, rows: r.units.iter().map(row).collect(), ..Table::default() }
        }
    };
    out.columns.extend([AGREED.into(), REASON.into()]);
    for (i, row) in out.rows.iter_mut().enumerate() {
        let entry = decided.get(&i).or_else(|| held.get(i).filter(|h| **h != Resolution::default())).cloned().unwrap_or_else(|| {
            let given: Vec<_> = r.units[i].ratings.iter().flatten().collect();
            Resolution { code: if given.len() >= 2 && !differ.contains(&i) { given[0].label() } else { String::new() }, reason: String::new() }
        });
        row.extend([entry.code, entry.reason]);
    }
    Ok(out)
}
