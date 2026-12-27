//! Coded segments exported from PrismQDA as CSV or Excel: one row for each code a coder gave a passage.
//!
//! A passage is a unit. Rows that name a unit ID belong to that unit. The others belong together when they start and end
//! at the same place, or, when the user chooses, when they overlap.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::Table;

const COLUMNS: [&str; 9] = ["Source", "Unit ID", "Code", "Coder", "Coder type", "Layer", "Text", "Start", "End"];

pub(crate) struct Passage<'a> {
    folder: &'a str,
    source: &'a str,
    unit: &'a str,
    pub code: &'a str,
    pub coder: &'a str,
    pub text: &'a str,
    pub start: u64,
    pub end: u64,
}

fn at(t: &Table, name: &str) -> Option<usize> {
    t.columns.iter().position(|c| c == name)
}

/// Whether the table is such an export.
pub fn is_export(t: &Table) -> bool {
    COLUMNS.iter().all(|c| at(t, c).is_some())
}

/// The coders' own codings of words, with how many areas and stretches, and how many agreed codes, were left out.
pub(crate) fn passages(t: &Table) -> (Vec<Passage<'_>>, usize, usize) {
    let [source, unit, code, coder, _, layer, text, start, end] = COLUMNS.map(|c| at(t, c).unwrap_or_default());
    let folder = at(t, "Folder");
    let (mut found, mut areas, mut agreed) = (Vec::new(), 0, 0);
    for r in &t.rows {
        if r[layer] == "final" {
            agreed += 1;
        } else if let (Ok(start), Ok(end)) = (r[start].parse(), r[end].parse()) {
            found.push(Passage { folder: folder.map_or("", |j| &r[j]), source: &r[source], unit: &r[unit], code: &r[code], coder: &r[coder], text: &r[text], start, end });
        } else {
            areas += 1;
        }
    }
    (found, areas, agreed)
}

/// Each passage's unit, as a number from 0, in the order of the export.
fn group(all: &[Passage], overlapping: bool) -> Vec<usize> {
    let mut unit = vec![0; all.len()];
    let mut next = 0;
    let mut named = HashMap::new();
    let mut loose: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (i, p) in all.iter().enumerate() {
        if p.unit.is_empty() {
            loose.entry((p.folder, p.source)).or_default().push(i);
        } else {
            unit[i] = *named.entry((p.folder, p.source, p.unit)).or_insert_with(|| {
                next += 1;
                next - 1
            });
        }
    }
    for mut list in loose.into_values() {
        list.sort_by_key(|&i| (all[i].start, all[i].end));
        let mut last: Option<(u64, u64)> = None;
        for i in list {
            let (start, end) = (all[i].start, all[i].end);
            let same = last.is_some_and(|l| l == (start, end) || (overlapping && start < l.1));
            if !same {
                next += 1;
            }
            unit[i] = next - 1;
            last = Some(match last {
                Some(l) if same => (l.0, l.1.max(end)),
                _ => (start, end),
            });
        }
    }
    unit
}

/// How many different passages overlap one that starts or ends elsewhere.
fn uneven(all: &[Passage]) -> usize {
    let mut spans: HashMap<usize, HashSet<(u64, u64)>> = HashMap::new();
    for (p, u) in all.iter().zip(group(all, true)).filter(|(p, _)| p.unit.is_empty()) {
        spans.entry(u).or_default().insert((p.start, p.end));
    }
    spans.values().filter(|s| s.len() > 1).map(HashSet::len).sum()
}

/// Whether any unit was coded by two coders when only passages with the same ends are matched.
pub fn matches_exactly(t: &Table) -> bool {
    let all = passages(t).0;
    let mut first = HashMap::new();
    let units = group(&all, false);
    all.iter().zip(units).any(|(p, u)| *first.entry(u).or_insert(p.coder) != p.coder)
}

/// The coders of one kind: AI models, or people.
fn coders_who_are(t: &Table, model: bool) -> Vec<String> {
    let (coder, kind) = (at(t, "Coder").unwrap_or_default(), at(t, "Coder type").unwrap_or_default());
    let mut found: Vec<String> = t.rows.iter().filter(|r| (r[kind] == "model") == model).map(|r| r[coder].clone()).collect();
    found.sort();
    found.dedup();
    found
}

/// The coders who are AI models. None for a file that is not PrismQDA's, which does not say.
pub fn models(t: &Table) -> Vec<String> {
    if is_export(t) { coders_who_are(t, true) } else { Vec::new() }
}

/// The models to leave out at first: all of them, when at least two people coded.
pub fn left_out(t: &Table) -> Vec<String> {
    if coders_who_are(t, false).len() >= 2 { models(t) } else { Vec::new() }
}

/// What the user should know about the export.
pub fn notes(t: &Table) -> Vec<String> {
    let (all, areas, agreed) = passages(t);
    let kind = at(t, "Coder type").unwrap_or_default();
    let mut notes = vec!["This is coding from PrismQDA. A passage that a coder left without any code is not in the export, so it counts as not rated by that coder.".to_string()];
    let several = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    if uneven(&all) > 0 {
        notes.push(format!("{} another that starts or ends at a different place. Choose below how to match them.", several(uneven(&all), "passage overlaps", "passages overlap")));
    }
    if t.rows.iter().any(|r| r[kind] == "model") {
        notes.push("Some of this coding was done by an AI model. Agreement with a model is not reliability between people, so say so if you report it.".into());
    }
    if areas > 0 {
        notes.push(format!("{} left out: only coded words are compared here.", several(areas, "coded area or stretch of a recording was", "coded areas or stretches of recordings were")));
    }
    if agreed > 0 {
        notes.push(format!("{} left out, so that only the coders' own codes are compared.", several(agreed, "code from the final layer was", "codes from the final layer were")));
    }
    notes
}

/// The name of each passage's document, with its folder where two share a name.
pub(crate) fn sources(all: &[Passage]) -> Vec<String> {
    let mut folders: HashMap<&str, HashSet<&str>> = HashMap::new();
    for p in all {
        folders.entry(p.source).or_default().insert(p.folder);
    }
    all.iter().map(|p| if folders[p.source].len() > 1 && !p.folder.is_empty() { format!("{}/{}", p.folder, p.source) } else { p.source.into() }).collect()
}

/// One row per unit, coder and code, with the columns Unit, Text, Coder and Code.
pub fn units(t: &Table, overlapping: bool) -> Result<Table, String> {
    if !is_export(t) {
        return Err("This file is not a PrismQDA export of coded segments.".into());
    }
    let (all, ..) = passages(t);
    if all.is_empty() {
        return Err("This export holds no words coded by a coder, so there is nothing to compare.".into());
    }
    let unit = group(&all, overlapping);
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    unit.iter().enumerate().for_each(|(i, u)| members.entry(*u).or_default().push(i));
    let sources = sources(&all);
    let mut order: Vec<&Vec<usize>> = members.values().collect();
    order.sort_by_key(|m| m[0]);
    let mut rows = Vec::new();
    for m in order {
        let p = &all[m[0]];
        let source = &sources[m[0]];
        let name = if p.unit.is_empty() {
            let (start, end) = m.iter().fold((u64::MAX, 0), |s, &i| (s.0.min(all[i].start), s.1.max(all[i].end)));
            format!("{source}, characters {} to {end}", start + 1)
        } else {
            format!("{source}: {}", p.unit)
        };
        let text = m.iter().map(|&i| all[i].text).max_by_key(|s| s.len()).unwrap_or_default();
        // A coder may give one unit the same code twice, on two parts of it.
        let mut seen = HashSet::new();
        for q in m.iter().map(|&i| &all[i]).filter(|q| seen.insert((q.coder, q.code))) {
            rows.push(vec![name.clone(), text.into(), q.coder.into(), q.code.into()]);
        }
    }
    Ok(Table { columns: ["Unit", "Text", "Coder", "Code"].map(String::from).to_vec(), rows, ..Table::default() })
}
