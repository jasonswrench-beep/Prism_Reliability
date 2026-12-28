//! Which columns hold what, and the request they make.

use std::collections::{HashMap, HashSet};

use prism_reliability_core::{Measurement, Rating, Request, Settings, Unit, FORMAT};
use serde::{Deserialize, Serialize};

use crate::{prismqda, Table, AGREED, REASON};

/// Columns are given by position, since two may share a name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Layout {
    /// One row per unit, one column per coder.
    Matrix { coders: Vec<usize> },
    /// One row per unit and coder.
    Long { coder: usize, rating: usize },
    /// Coded segments from PrismQDA, whose columns are known. `overlapping` makes one unit of passages that overlap;
    /// otherwise only passages that start and end at the same place are the same unit.
    PrismQda { overlapping: bool },
}

/// How units that carry several codes are written and compared.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Several {
    /// What stands between the codes in one cell. Empty when each cell holds one code, on rows of their own.
    pub separator: String,
    /// Compare this one code, as present or absent. All of a unit's codes are compared as a set without it.
    #[serde(default)]
    pub code: Option<String>,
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
    /// Set when a unit can carry several codes.
    #[serde(default)]
    pub several: Option<Several>,
    /// Coders who are not compared, for the layouts where rows name the coder.
    #[serde(default)]
    pub leave_out: Vec<String>,
    /// Codes that differ only in capital letters or spaces are the same code.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub any_case: bool,
    /// Entries that mean "no rating", besides an empty cell.
    pub missing: Vec<String>,
    pub measurement: Measurement,
    pub categories: Option<Vec<String>>,
    #[serde(default)]
    pub settings: Settings,
}

pub(crate) fn words(name: &str) -> Vec<String> {
    name.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// A first guess for the user to correct.
pub fn suggest(t: &Table) -> Mapping {
    if prismqda::is_export(t) {
        let mut m = Mapping {
            layout: Layout::PrismQda { overlapping: !prismqda::matches_exactly(t) },
            unit: None,
            text: None,
            agreed: None,
            reason: None,
            several: None,
            leave_out: prismqda::left_out(t),
            any_case: false,
            missing: Vec::new(),
            measurement: Measurement::Nominal,
            categories: None,
            settings: Settings::default(),
        };
        if request(t, &m).is_err() {
            m.several = Some(Several::default());
        }
        return m;
    }
    let named = |j: usize, any: &[&str]| words(&t.columns[j]).iter().any(|w| any.contains(&w.as_str()));
    let find = |any: &[&str]| (0..t.columns.len()).find(|&j| named(j, any));
    let filled = |j: usize| t.rows.iter().map(move |r| r[j].as_str()).filter(|c| !c.is_empty());
    let distinct = |j: usize| filled(j).collect::<HashSet<_>>().len();
    let unit = find(&["unit", "id", "case", "item", "segment", "excerpt"]).or_else(|| (distinct(0) == t.rows.len() && t.columns.len() > 2 && !named(0, &["coder", "rater"])).then_some(0));
    let called = |name: &str| t.columns.iter().position(|c| c.eq_ignore_ascii_case(name));
    let (agreed, reason) = (called(AGREED), called(REASON));
    let ours = |j: usize| Some(j) == agreed || Some(j) == reason;
    let average = |j: usize| filled(j).map(str::len).sum::<usize>() / filled(j).count().max(1);
    let text = called("text").filter(|&j| Some(j) != unit).or_else(|| (0..t.columns.len()).filter(|&j| Some(j) != unit && !ours(j) && average(j) >= 25).max_by_key(|&j| average(j)));

    // A column simply called "coder" whose names repeat, beside a column of codes, is one row per unit and coder.
    let one_of = |any: &[&str]| (0..t.columns.len()).find(|&j| Some(j) != unit && words(&t.columns[j]).len() == 1 && named(j, any));
    let layout = match (one_of(&["coder", "rater", "observer", "judge"]), one_of(&["code", "rating", "score", "category", "value"])) {
        (Some(coder), Some(rating)) if unit.is_some() && distinct(coder) < t.rows.len() => Layout::Long { coder, rating },
        _ => Layout::Matrix { coders: (0..t.columns.len()).filter(|&j| Some(j) != unit && Some(j) != text && !ours(j) && filled(j).next().is_some()).collect() },
    };
    let ratings: Vec<usize> = match &layout {
        Layout::Matrix { coders } => coders.clone(),
        Layout::Long { rating, .. } => vec![*rating],
        Layout::PrismQda { .. } => Vec::new(),
    };
    let missing: Vec<String> = ["NA", "N/A", "n/a", "NaN", "."].iter().filter(|m| ratings.iter().any(|&j| filled(j).any(|c| c == **m))).map(|m| m.to_string()).collect();
    // Cells such as "Cost; Access", where a part is also found in another cell, hold several codes.
    let holds_several = |s: &str| {
        let mut cells: HashMap<&str, usize> = HashMap::new();
        let mut split = false;
        for c in ratings.iter().flat_map(|&j| filled(j)) {
            let parts: HashSet<&str> = c.split(s).map(str::trim).filter(|p| !p.is_empty()).collect();
            split |= parts.len() > 1;
            parts.into_iter().for_each(|p| *cells.entry(p).or_default() += 1);
        }
        split && cells.values().any(|n| *n > 1)
    };
    let several = [";", "|"].into_iter().find(|s| holds_several(s)).map(|s| Several { separator: s.into(), code: None });
    let found: HashSet<&str> = ratings.iter().flat_map(|&j| filled(j)).filter(|c| !missing.iter().any(|m| m == c)).collect();
    // Many different numbers are measurements. A few could be categories or a scale, which only the user knows.
    let measurement = if found.len() > 10 && found.iter().all(|c| c.parse::<f64>().is_ok_and(f64::is_finite)) { Measurement::Interval } else { Measurement::Nominal };
    Mapping { layout, unit, text, agreed, reason, several, leave_out: Vec::new(), any_case: false, missing, measurement, categories: None, settings: Settings::default() }
}

fn check(t: &Table, m: &Mapping) -> Result<(), String> {
    let mut used: Vec<usize> = match &m.layout {
        Layout::Matrix { coders } => coders.clone(),
        Layout::Long { coder, rating } => vec![*coder, *rating],
        Layout::PrismQda { .. } => Vec::new(),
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
    if let Layout::PrismQda { overlapping } = m.layout {
        let long = prismqda::units(t, overlapping)?;
        let mut seen = HashSet::new();
        if let Some(r) = long.rows.iter().filter(|r| m.several.is_none() && !m.leave_out.contains(&r[2])).find(|r| !seen.insert((&r[0], &r[2]))) {
            return Err(format!("{} gave more than one code to \"{}\". Choose that a unit can carry more than one code.", r[2], r[0]));
        }
        return request(&long, &Mapping { layout: Layout::Long { coder: 2, rating: 3 }, unit: Some(0), text: Some(1), agreed: None, reason: None, ..m.clone() });
    }
    check(t, m)?;
    let rating = |c: &str| {
        let given = !c.is_empty() && !m.missing.iter().any(|x| x.trim() == c);
        given.then(|| match &m.several {
            None => Rating::Label(c.to_string()),
            Some(s) if s.separator.trim().is_empty() => Rating::Set(vec![c.to_string()]),
            Some(s) => Rating::Set(c.split(s.separator.trim()).map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect()),
        })
    };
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
                if m.leave_out.contains(&row[*coder]) {
                    continue;
                }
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
                if !seen.insert((u, c)) && m.several.is_none() {
                    return Err(format!("{} rated unit {} more than once (data row {}). Each coder needs one rating per unit, unless you choose that a unit can carry several codes.", row[*coder], row[unit], i + 1));
                }
                let r = &mut units[u];
                r.text = r.text.take().or_else(|| words(row));
                if r.ratings.len() <= c {
                    r.ratings.resize(c + 1, None);
                }
                match (&mut r.ratings[c], rating(&row[*code])) {
                    (Some(Rating::Set(had)), Some(Rating::Set(more))) => had.extend(more),
                    (Some(_), None) => {}
                    (cell, new) => *cell = new,
                }
            }
            units.iter_mut().for_each(|u| u.ratings.resize(coders.len(), None));
            (coders, units)
        }
        Layout::PrismQda { .. } => unreachable!("read as rows above"),
    };
    let r = Request { format: FORMAT, sent_by: None, measurement: m.measurement, coders, models: Vec::new(), categories: m.categories.clone(), code: m.several.as_ref().and_then(|s| s.code.clone()), units, settings: m.settings.clone() };
    Ok(if m.any_case { joined(r) } else { r })
}

/// The request with codes that differ only in capital letters or spaces made one, under the spelling used most often.
pub fn joined(mut r: Request) -> Request {
    let plain = |c: &str| c.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let mut spelled: Vec<(String, usize)> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for c in r.units.iter().flat_map(|u| u.ratings.iter().flatten()).flat_map(Rating::codes) {
        let i = *at.entry(c.clone()).or_insert_with(|| {
            spelled.push((c, 0));
            spelled.len() - 1
        });
        spelled[i].1 += 1;
    }
    let mut most: HashMap<String, (String, usize)> = HashMap::new();
    for (c, n) in spelled {
        let best = most.entry(plain(&c)).or_insert_with(|| (c.clone(), n));
        if n > best.1 {
            *best = (c, n);
        }
    }
    let one = |c: &String| most.get(&plain(c)).map_or_else(|| c.clone(), |b| b.0.clone());
    let each = |codes: &[String]| {
        let mut seen = HashSet::new();
        codes.iter().map(one).filter(|c| seen.insert(c.clone())).collect::<Vec<_>>()
    };
    for x in r.units.iter_mut().flat_map(|u| u.ratings.iter_mut().flatten()) {
        match x {
            Rating::Label(c) => *c = one(c),
            Rating::Set(codes) => *codes = each(codes),
            Rating::Number(_) => {}
        }
    }
    r.categories = r.categories.map(|c| each(&c));
    r.code = r.code.as_ref().map(one);
    r
}

/// The different codes in the data, for the user to put in order or pick from.
pub fn categories(t: &Table, m: &Mapping) -> Result<Vec<String>, String> {
    Ok(prism_reliability_core::categories(&request(t, m)?))
}

/// Every coder that rows name, those left out included. None where each coder has a column.
pub fn coders(t: &Table, m: &Mapping) -> Vec<String> {
    let column = match m.layout {
        Layout::Matrix { .. } => None,
        Layout::Long { coder, .. } => Some(coder),
        Layout::PrismQda { .. } => t.columns.iter().position(|c| c == "Coder"),
    };
    let mut found = Vec::new();
    for name in column.into_iter().flat_map(|j| t.rows.iter().filter_map(move |r| r.get(j))) {
        if !name.is_empty() && !found.contains(name) {
            found.push(name.clone());
        }
    }
    found
}
