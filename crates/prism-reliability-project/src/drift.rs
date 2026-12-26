//! Coder drift within one round, drawn and put in words.

use prism_reliability_core::{drift, Coefficient, Request};
use serde::Serialize;

use crate::chart::{Chart, Mark};
use crate::{plural, Style};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Drift {
    pub coefficient: Coefficient,
    pub size: usize,
    pub windows: Vec<Window>,
    pub findings: Vec<String>,
    pub svg: String,
    pub alt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Window {
    /// The names of the first and last unit, and their places counted from 1.
    pub first: String,
    pub last: String,
    pub from: usize,
    pub to: usize,
    pub value: Option<f64>,
    pub below: bool,
}

pub fn follow(r: &Request, coefficient: Coefficient, size: usize, threshold: Option<f64>, number: Style) -> Result<Drift, String> {
    let windows: Vec<Window> = drift::drift(r, coefficient, size)?
        .into_iter()
        .map(|w| Window { first: r.units[w.from].id.clone(), last: r.units[w.to].id.clone(), from: w.from + 1, to: w.to + 1, value: w.value, below: w.value.zip(threshold).is_some_and(|(v, t)| v < t) })
        .collect();
    let span = |w: &Window| format!("units {} to {} in the file", w.from, w.to);
    let mut findings = Vec::new();
    match windows.iter().filter(|w| w.value.is_some()).min_by(|a, b| a.value.partial_cmp(&b.value).expect("finite")) {
        Some(low) => findings.push(format!("Agreement was lowest, at {}, over {}.", number(low.value.unwrap_or_default()), span(low))),
        None => findings.push("The coefficient is undefined in every window, because the ratings in each do not vary enough.".into()),
    }
    if let Some(t) = threshold {
        let below = windows.iter().filter(|w| w.below).count();
        findings.push(match windows.iter().find(|w| w.below) {
            Some(first) => format!("It fell below the threshold of {} in {below} of {}, first over {}.", number(t), plural(windows.len(), "window"), span(first)),
            None => format!("It never fell below the threshold of {}.", number(t)),
        });
    }
    let undefined = windows.iter().filter(|w| w.value.is_none()).count();
    if undefined > 0 && undefined < windows.len() {
        findings.push(format!("It is undefined in {}, where the ratings do not vary enough. The line has a gap there.", plural(undefined, "window")));
    }
    let alt = format!("{} over a moving window of {size} units. {}", coefficient.name(), findings.join(" "));
    let marks = windows
        .iter()
        .map(|w| Mark { label: w.to.to_string(), tip: format!("Units {} to {}: {}{}", w.from, w.to, w.value.map_or("undefined".into(), number), if w.below { ". Below the threshold" } else { "" }), value: w.value, range: None, below: w.below })
        .collect();
    let threshold = threshold.map(|t| (t, format!("Threshold {}", number(t))));
    let svg = Chart { alt: alt.clone(), x: "Last unit of the window, by its place in the file".into(), y: coefficient.name().into(), marks, threshold, rolling: true, number }.svg();
    Ok(Drift { coefficient, size, windows, findings, svg, alt })
}
