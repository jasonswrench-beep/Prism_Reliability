//! Where each coder's passages start and stop, read from rows of one passage each.

use std::collections::{BTreeMap, HashMap};

use prism_reliability_core::passages::{Document, Passage, Request};
use prism_reliability_core::Settings;
use serde::{Deserialize, Serialize};

use crate::mapping::words;
use crate::{prismqda, Table};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Columns {
    /// PrismQDA's export, whose columns are known.
    PrismQda,
    /// Chosen columns, by position. The coder, code, start and end are needed.
    Chosen {
        /// All rows are one document without it.
        document: Option<usize>,
        coder: Option<usize>,
        code: Option<usize>,
        start: Option<usize>,
        end: Option<usize>,
        text: Option<usize>,
        /// The document's full length, the same on each of its rows.
        length: Option<usize>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Positions {
    pub columns: Columns,
    /// The end is the last position of the passage, and not the first after it.
    #[serde(default)]
    pub end_included: bool,
    /// Full lengths the user typed, by document. They go before the file's.
    #[serde(default)]
    pub lengths: BTreeMap<String, f64>,
    /// Every coder went through every document, so one without a passage there marked nothing on purpose.
    #[serde(default)]
    pub all_coded: bool,
    #[serde(default)]
    pub leave_out: Vec<String>,
    #[serde(default)]
    pub settings: Settings,
}

impl Positions {
    /// Nothing chosen yet, for a file that gives no hint.
    pub fn unknown() -> Positions {
        Positions { columns: Columns::Chosen { document: None, coder: None, code: None, start: None, end: None, text: None, length: None }, end_included: false, lengths: BTreeMap::new(), all_coded: false, leave_out: Vec::new(), settings: Settings::default() }
    }

    /// A stretch's first and last place, counted the way the file counts them. PrismQDA's are shown from 1, as in the
    /// names of its passages.
    pub fn shown(&self, start: f64, end: f64) -> (f64, f64) {
        match self.columns {
            Columns::PrismQda => (start + 1.0, end),
            Columns::Chosen { .. } => (start, end - f64::from(self.end_included)),
        }
    }
}

/// A first guess. `None` when the file does not seem to say where passages start and end.
pub fn suggest(t: &Table) -> Option<Positions> {
    let positions = |columns, leave_out| Positions { columns, leave_out, ..Positions::unknown() };
    if prismqda::is_export(t) {
        return (!prismqda::passages(t).0.is_empty()).then(|| positions(Columns::PrismQda, prismqda::left_out(t)));
    }
    let mut taken = Vec::new();
    let mut find = |any: &[&str]| {
        let j = (0..t.columns.len()).find(|j| !taken.contains(j) && words(&t.columns[*j]).iter().any(|w| any.contains(&w.as_str())));
        taken.extend(j);
        j
    };
    let (start, end) = (find(&["start", "begin", "from", "onset"]), find(&["end", "stop", "to", "offset"]));
    let coder = find(&["coder", "rater", "observer", "annotator", "judge"]);
    let code = find(&["code", "category", "label", "theme", "value"]);
    let (length, document) = (find(&["length"]), find(&["document", "source", "file", "transcript", "doc", "interview"]));
    let text = find(&["text", "words", "excerpt", "passage"]);
    (start.is_some() && end.is_some() && coder.is_some()).then(|| positions(Columns::Chosen { document, coder, code, start, end, text, length }, Vec::new()))
}

/// Every coder the rows name, those left out included.
pub fn coders(t: &Table, p: &Positions) -> Vec<String> {
    let column = match &p.columns {
        Columns::PrismQda => t.columns.iter().position(|c| c == "Coder"),
        Columns::Chosen { coder, .. } => *coder,
    };
    let mut found: Vec<String> = Vec::new();
    for name in column.into_iter().flat_map(|j| t.rows.iter().filter_map(move |r| r.get(j))) {
        if !name.is_empty() && !found.contains(name) {
            found.push(name.clone());
        }
    }
    found
}

/// The documents with where the last passage in each ends, and the length the file gives.
pub fn documents(t: &Table, p: &Positions) -> Result<Vec<(String, f64, Option<f64>)>, String> {
    let r = request(t, &Positions { lengths: BTreeMap::new(), ..p.clone() })?;
    Ok(r.documents.into_iter().map(|d| (d.id, d.passages.iter().map(|p| p.end).fold(0.0, f64::max), d.length)).collect())
}

/// Numbers names in the order they come.
#[derive(Default)]
struct Names {
    all: Vec<String>,
    at: HashMap<String, usize>,
}

impl Names {
    fn place(&mut self, name: &str) -> usize {
        *self.at.entry(name.into()).or_insert_with(|| {
            self.all.push(name.into());
            self.all.len() - 1
        })
    }
}

/// The request for the table read this way.
pub fn request(t: &Table, p: &Positions) -> Result<Request, String> {
    let (mut coders, mut codes, mut names) = (Names::default(), Names::default(), Names::default());
    let mut documents: Vec<Document> = Vec::new();
    let mut document = |name: &str| {
        let d = names.place(name);
        if d == documents.len() {
            documents.push(Document { id: name.into(), length: None, coders: Vec::new(), passages: Vec::new() });
        }
        d
    };
    let mut read: Vec<(usize, Option<f64>, usize, Option<Passage>)> = Vec::new();
    match &p.columns {
        Columns::PrismQda => {
            if !prismqda::is_export(t) {
                return Err("This file is not a PrismQDA export of coded segments.".into());
            }
            let all = prismqda::passages(t).0;
            for (q, source) in all.iter().zip(prismqda::sources(&all)).filter(|(q, _)| !p.leave_out.iter().any(|x| x == q.coder)) {
                let coder = coders.place(q.coder);
                let passage = Passage { coder, code: codes.place(q.code), start: q.start as f64, end: q.end as f64, text: Some(q.text.into()).filter(|s: &String| !s.is_empty()) };
                read.push((document(&source), None, coder, Some(passage)));
            }
        }
        Columns::Chosen { document: named, coder, code, start, end, text, length } => {
            let (Some(coder), Some(code), Some(start), Some(end)) = (*coder, *code, *start, *end) else {
                return Err("Choose the columns that hold the coder's name, the code, and where each passage starts and ends.".into());
            };
            let mut used: Vec<usize> = [Some(coder), Some(code), Some(start), Some(end), *named, *text, *length].into_iter().flatten().collect();
            if used.iter().any(|j| *j >= t.columns.len()) {
                return Err("A column that was chosen is not in this file.".into());
            }
            used.sort_unstable();
            if let Some(w) = used.windows(2).find(|w| w[0] == w[1]) {
                return Err(format!("The column \"{}\" is chosen for two things.", t.columns[w[0]]));
            }
            for (i, row) in t.rows.iter().enumerate().filter(|(_, r)| !p.leave_out.contains(&r[coder]) && r.iter().any(|c| !c.is_empty())) {
                let number = |j: usize, what: &str| row[j].parse::<f64>().ok().filter(|x| x.is_finite()).ok_or_else(|| format!("Data row {} has no number for {what}: \"{}\".", i + 1, row[j]));
                if row[coder].is_empty() {
                    return Err(format!("Data row {} has no coder.", i + 1));
                }
                let name = named.map_or("Document", |j| &row[j]);
                if name.is_empty() {
                    return Err(format!("Data row {} has no document.", i + 1));
                }
                let long = length.filter(|&j| !row[j].is_empty()).map(|j| number(j, "the document's length")).transpose()?;
                let who = coders.place(&row[coder]);
                // A row with a coder and nothing else says that coder marked nothing in the document.
                let passage = if row[start].is_empty() && row[end].is_empty() && row[code].is_empty() {
                    None
                } else if row[code].is_empty() {
                    return Err(format!("Data row {} has no code.", i + 1));
                } else {
                    let end = number(end, "the end")? + f64::from(p.end_included);
                    Some(Passage { coder: who, code: codes.place(&row[code]), start: number(start, "the start")?, end, text: text.map(|j| row[j].clone()).filter(|s| !s.is_empty()) })
                };
                read.push((document(name), long, who, passage));
            }
        }
    }
    for (d, long, coder, passage) in read {
        let d = &mut documents[d];
        if let Some((a, b)) = d.length.zip(long).filter(|(a, b)| a != b) {
            return Err(format!("\"{}\" has two lengths in this file, {a} and {b}.", d.id));
        }
        d.length = d.length.or(long);
        match passage {
            Some(p) => d.passages.push(p),
            None => d.coders.push(coder),
        }
    }
    for d in &mut documents {
        d.length = p.lengths.get(&d.id).copied().or(d.length);
        if p.all_coded {
            d.coders = (0..coders.all.len()).collect();
        }
    }
    // Codes in order of name, so that the order of the rows changes nothing.
    let mut sorted: Vec<usize> = (0..codes.all.len()).collect();
    sorted.sort_by(|a, b| codes.all[*a].cmp(&codes.all[*b]));
    let mut place = vec![0; sorted.len()];
    sorted.iter().enumerate().for_each(|(to, &from)| place[from] = to);
    documents.iter_mut().flat_map(|d| &mut d.passages).for_each(|p| p.code = place[p.code]);
    Ok(Request { coders: coders.all, codes: sorted.iter().map(|&i| codes.all[i].clone()).collect(), documents, settings: p.settings.clone() })
}
