//! Which columns hold what, and the request they make.

use std::collections::{HashMap, HashSet};

use prism_reliability_core::{Measurement, Rating, Request, Settings, Unit, FORMAT};
use serde::{Deserialize, Serialize};

use crate::{Table, AGREED, REASON};

/// Columns are given by position, since two may share a name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Layout {
    /// One row per unit, one column per coder.
    Matrix { coders: Vec<usize> },
    /// One row per unit and coder.
    Long { coder: usize, rating: usize },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mapping {
    pub layout: Layout,
    /// The unit's name. Rows are numbered without one; the long layout needs one.
    pub unit: Option<usize>,
    /// The words of the unit, for the disagreement list.
    pub text: Option<usize>,
    /// The codes the team agreed on for units where coders differed, and why, from a file saved by this program.
    #[serde(default)]
    pub agreed: Option<usize>,
    #[serde(default)]
    pub reason: Option<usize>,
    /// Entries that mean "no rating", besides an empty cell.
    pub missing: Vec<String>,
    pub measurement: Measurement,
    pub categories: Option<Vec<String>>,
    #[serde(default)]
    pub settings: Settings,
}

fn words(name: &str) -> Vec<String> {
    name.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// A first guess for the user to correct.
pub fn suggest(t: &Table) -> Mapping {
    let named = |j: usize, any: &[&str]| words(&t.columns[j]).iter().any(|w| any.contains(&w.as_str()));
    let find = |any: &[&str]| (0..t.columns.len()).find(|&j| named(j, any));
    let filled = |j: usize| t.rows.iter().map(move |r| r[j].as_str()).filter(|c| !c.is_empty());
    let distinct = |j: usize| filled(j).collect::<HashSet<_>>().len();
    let unit = find(&["unit", "id", "case", "item", "segment", "excerpt"]).or_else(|| (distinct(0) == t.rows.len() && t.columns.len() > 2 && !named(0, &["coder", "rater"])).then_some(0));
    let called = |name: &str| t.columns.iter().position(|c| c.eq_ignore_ascii_case(name));
    let (agreed, reason) = (called(AGREED), called(REASON));
    let ours = |j: usize| Some(j) == agreed || Some(j) == reason;
    let average = |j: usize| filled(j).map(str::len).sum::<usize>() / filled(j).count().max(1);
    let text = (0..t.columns.len()).filter(|&j| Some(j) != unit && !ours(j) && average(j) >= 25).max_by_key(|&j| average(j));

    // A column simply called "coder" whose names repeat, beside a column of codes, is one row per unit and coder.
    let one_of = |any: &[&str]| (0..t.columns.len()).find(|&j| Some(j) != unit && words(&t.columns[j]).len() == 1 && named(j, any));
    let layout = match (one_of(&["coder", "rater", "observer", "judge"]), one_of(&["code", "rating", "score", "category", "value"])) {
        (Some(coder), Some(rating)) if unit.is_some() && distinct(coder) < t.rows.len() => Layout::Long { coder, rating },
        _ => Layout::Matrix { coders: (0..t.columns.len()).filter(|&j| Some(j) != unit && Some(j) != text && !ours(j) && filled(j).next().is_some()).collect() },
    };
    let ratings: Vec<usize> = match &layout {
        Layout::Matrix { coders } => coders.clone(),
        Layout::Long { rating, .. } => vec![*rating],
    };
    let missing: Vec<String> = ["NA", "N/A", "n/a", "NaN", "."].iter().filter(|m| ratings.iter().any(|&j| filled(j).any(|c| c == **m))).map(|m| m.to_string()).collect();
    let found: HashSet<&str> = ratings.iter().flat_map(|&j| filled(j)).filter(|c| !missing.iter().any(|m| m == c)).collect();
    // Many different numbers are measurements. A few could be categories or a scale, which only the user knows.
    let measurement = if found.len() > 10 && found.iter().all(|c| c.parse::<f64>().is_ok_and(f64::is_finite)) { Measurement::Interval } else { Measurement::Nominal };
    Mapping { layout, unit, text, agreed, reason, missing, measurement, categories: None, settings: Settings::default() }
}

fn check(t: &Table, m: &Mapping) -> Result<(), String> {
    let mut used: Vec<usize> = match &m.layout {
        Layout::Matrix { coders } => coders.clone(),
        Layout::Long { coder, rating } => vec![*coder, *rating],
    };
    used.extend(m.unit);
    used.extend([m.text, m.agreed, m.reason].into_iter().flatten());
    if used.iter().any(|j| *j >= t.columns.len()) {
        return Err("A column that was chosen is not in this file.".into());
    }
    let mut seen = HashSet::new();
    if let Some(j) = used.iter().find(|j| !seen.insert(**j)) {
        return Err(format!("The column \"{}\" is chosen for two things.", t.columns[*j]));
    }
    Ok(())
}

/// The request for the table read this way.
pub fn request(t: &Table, m: &Mapping) -> Result<Request, String> {
    check(t, m)?;
    let rating = |c: &str| (!c.is_empty() && !m.missing.iter().any(|x| x.trim() == c)).then(|| Rating::Label(c.to_string()));
    let words = |row: &[String]| m.text.map(|j| row[j].clone()).filter(|s| !s.is_empty());
    let (coders, units) = match &m.layout {
        Layout::Matrix { coders } => {
            if coders.len() < 2 {
                return Err("Choose at least two columns of ratings, one for each coder.".into());
            }
            let units = t
                .rows
                .iter()
                .enumerate()
                .map(|(i, row)| Unit {
                    id: m.unit.map(|j| row[j].clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| (i + 1).to_string()),
                    text: words(row),
                    ratings: coders.iter().map(|&j| rating(&row[j])).collect(),
                })
                .collect();
            (coders.iter().map(|&j| t.columns[j].clone()).collect(), units)
        }
        Layout::Long { coder, rating: code } => {
            let unit = m.unit.ok_or("With one row per unit and coder, choose the column that names the unit.")?;
            let mut coders: Vec<String> = Vec::new();
            let mut coder_at = HashMap::new();
            let mut units: Vec<Unit> = Vec::new();
            let mut unit_at = HashMap::new();
            let mut seen = HashSet::new();
            for (i, row) in t.rows.iter().enumerate() {
                if row[unit].is_empty() || row[*coder].is_empty() {
                    return Err(format!("Data row {} has no {}.", i + 1, if row[unit].is_empty() { "unit" } else { "coder" }));
                }
                let c = *coder_at.entry(row[*coder].as_str()).or_insert_with(|| {
                    coders.push(row[*coder].clone());
                    coders.len() - 1
                });
                let u = *unit_at.entry(row[unit].as_str()).or_insert_with(|| {
                    units.push(Unit { id: row[unit].clone(), text: None, ratings: Vec::new() });
                    units.len() - 1
                });
                if !seen.insert((u, c)) {
                    return Err(format!("{} rated unit {} more than once (data row {}). Each coder needs one rating per unit.", row[*coder], row[unit], i + 1));
                }
                let r = &mut units[u];
                r.text = r.text.take().or_else(|| words(row));
                if r.ratings.len() <= c {
                    r.ratings.resize(c + 1, None);
                }
                r.ratings[c] = rating(&row[*code]);
            }
            units.iter_mut().for_each(|u| u.ratings.resize(coders.len(), None));
            (coders, units)
        }
    };
    Ok(Request { format: FORMAT, sent_by: None, measurement: m.measurement, coders, categories: m.categories.clone(), units, settings: m.settings.clone() })
}

/// The different ratings in the data, for the user to put in order.
pub fn categories(t: &Table, m: &Mapping) -> Result<Vec<String>, String> {
    Ok(prism_reliability_core::categories(&request(t, m)?))
}
