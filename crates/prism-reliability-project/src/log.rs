//! The reliability log: the same coefficient for every round, side by side.

use prism_reliability_core::{Coefficient, Interval};
use serde::Serialize;

use crate::chart::{Chart, Mark};
use crate::{percent, plural, Project, Round, Style};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Log {
    pub coefficient: Coefficient,
    /// The coefficients that can be followed. Those more rounds have come first.
    pub options: Vec<Coefficient>,
    /// One for each round.
    pub rows: Vec<Row>,
    /// What happened from each round to the next, and what makes the rounds hard to compare.
    pub changes: Vec<String>,
    pub cautions: Vec<String>,
    /// The reliability of each code in each round, where the rounds have codes.
    pub codes: Vec<Code>,
    pub svg: String,
    pub alt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    /// `None` when this round has no such coefficient, or it is undefined there.
    pub value: Option<f64>,
    pub interval: Option<Interval>,
    pub confidence: f64,
    pub percent_agreement: Option<f64>,
    pub units: usize,
    /// From the round before.
    pub change: Option<f64>,
    pub below: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Code {
    pub name: String,
    /// Krippendorff's alpha for the code against the rest, in each round. `None` where it was not used or is undefined.
    pub alphas: Vec<Option<f64>>,
}

/// The coefficients some round has that can stand alone, most widely shared first.
fn options(rounds: &[Round]) -> Vec<Coefficient> {
    let mut found: Vec<(usize, Coefficient)> = Vec::new();
    // The rounds' own leading coefficients come first among equals.
    let every = rounds.iter().map(|r| r.lead).chain(rounds.iter().flat_map(|r| r.report.values.iter().map(|v| v.coefficient)));
    for c in every.filter(|c| c.can_lead()) {
        if !found.iter().any(|f| f.1 == c) {
            found.push((rounds.iter().filter(|r| r.report.values.iter().any(|v| v.coefficient == c)).count(), c));
        }
    }
    found.sort_by_key(|f| std::cmp::Reverse(f.0));
    found.into_iter().map(|f| f.1).collect()
}

/// `None` for a project with no rounds. `wanted` is followed when some round has it.
pub fn log(p: &Project, wanted: Option<Coefficient>, number: Style) -> Option<Log> {
    let options = options(&p.rounds);
    let coefficient = wanted.filter(|w| options.contains(w)).or(options.first().copied())?;
    let mut rows: Vec<Row> = Vec::new();
    for r in &p.rounds {
        let of = |c| r.report.values.iter().find(|v| v.coefficient == c);
        let v = of(coefficient);
        let value = v.and_then(|v| v.value);
        rows.push(Row {
            value,
            interval: v.and_then(|v| v.interval()).cloned(),
            confidence: r.mapping.settings.confidence,
            percent_agreement: of(Coefficient::PercentAgreement).and_then(|v| v.value),
            units: v.map_or(0, |v| v.units),
            change: rows.last().and_then(|l| Some(value? - l.value?)),
            below: value.zip(p.threshold).is_some_and(|(v, t)| v < t),
        });
    }

    let name = |i: usize| p.rounds[i].details.name.as_str();
    let changes = (1..rows.len())
        .filter_map(|i| {
            let by = rows[i].change?;
            let (a, b) = (&p.rounds[i - 1].details.codebook, &p.rounds[i].details.codebook);
            let codebook = if a != b && !a.is_empty() && !b.is_empty() { format!(" The codebook changed from {a} to {b} between them.") } else { String::new() };
            let moved = match number(by.abs()) {
                same if same == number(0.0) => format!("{} and {} have the same value.", name(i - 1), name(i)),
                by_words => format!("{} is {by_words} {} than {}.", name(i), if by > 0.0 { "higher" } else { "lower" }, name(i - 1)),
            };
            let overlap = match (&rows[i - 1].interval, &rows[i].interval) {
                (Some(x), Some(y)) if x.low <= y.high && y.low <= x.high => " Their intervals overlap, so chance may explain the difference.",
                (Some(_), Some(_)) => " Their intervals do not overlap.",
                _ => "",
            };
            Some(format!("{moved}{overlap}{codebook}"))
        })
        .collect();

    let differs = |same: fn(&Round, &Round) -> bool| p.rounds.windows(2).any(|w| !same(&w[0], &w[1]));
    let sorted = |v: &[String]| {
        let mut v = v.to_vec();
        v.sort();
        v
    };
    let mut cautions = Vec::new();
    if p.rounds.windows(2).any(|w| sorted(&w[0].report.coders) != sorted(&w[1].report.coders)) {
        cautions.push("Not every round had the same coders, so a change may come from the people and not from the codebook.".into());
    }
    if differs(|a, b| a.report.measurement == b.report.measurement) {
        cautions.push("Not every round has the same level of measurement, so their values are not directly comparable.".into());
    }
    if differs(|a, b| a.report.code == b.report.code && a.report.several == b.report.several) {
        cautions.push("Some rounds compare one code or sets of codes and others do not, so their values are not directly comparable.".into());
    }
    let missing: Vec<&str> = (0..rows.len()).filter(|&i| rows[i].value.is_none()).map(name).collect();
    if !missing.is_empty() {
        cautions.push(format!("{} has no value for {}.", coefficient.name(), missing.join(", ")));
    }

    let mut codes: Vec<Code> = Vec::new();
    for (i, r) in p.rounds.iter().enumerate() {
        for c in &r.report.by_category {
            let name = &r.report.codes[c.category];
            let place = codes.iter().position(|k| k.name == *name).unwrap_or_else(|| {
                codes.push(Code { name: name.clone(), alphas: vec![None; p.rounds.len()] });
                codes.len() - 1
            });
            codes[place].alphas[i] = c.alpha;
        }
    }

    let marks = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let interval = r.interval.as_ref().map(|x| format!(", {}% interval {} to {}", level(r.confidence), number(x.low), number(x.high))).unwrap_or_default();
            let below = if r.below { ". Below the threshold" } else { "" };
            Mark {
                label: name(i).into(),
                tip: r.value.map_or(format!("{}: no value", name(i)), |v| format!("{}: {}{interval}, {}{below}", name(i), number(v), plural(r.units, "unit"))),
                value: r.value,
                range: r.interval.as_ref().map(|x| (x.low, x.high)),
                below: r.below,
            }
        })
        .collect();
    let said: Vec<String> = (0..rows.len()).map(|i| format!("{}, {}", name(i), rows[i].value.map_or("no value".into(), number))).collect();
    let alt = format!("{} for each round with its interval: {}.", coefficient.name(), said.join("; "));
    let threshold = p.threshold.map(|t| (t, format!("Threshold {}", number(t))));
    let svg = Chart { alt: alt.clone(), x: "Round".into(), y: coefficient.name().into(), marks, threshold, rolling: false, number }.svg();
    Some(Log { coefficient, options, rows, changes, cautions, codes, svg, alt })
}

/// A confidence level as a percentage, without a needless decimal.
pub(crate) fn level(confidence: f64) -> f64 {
    (confidence * 1000.0).round() / 10.0
}

impl Row {
    /// In the words of a table cell, for reports.
    pub(crate) fn percent_words(&self) -> String {
        self.percent_agreement.map_or("—".into(), percent)
    }
}
