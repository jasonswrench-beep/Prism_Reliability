//! A report on one or more rounds: chosen parts, laid out once and written in any format.

use prism_reliability_core::passages::{self, Measure};
use prism_reliability_core::{apa, conventions, Coefficient, Interval, Measurement, Test};
use prism_reliability_import::{to_csv, Table as Sheet};
use serde::{Deserialize, Serialize};

use crate::drift::follow;
use crate::log::{level, log};
use crate::{docx, html, in_print, pdf, percent, place, plural, Details, PassageCheck, Project, Round, Source};

/// What goes in, for each round.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Parts {
    pub log: bool,
    pub write_up: bool,
    pub coefficients: bool,
    pub categories: bool,
    pub pairs: bool,
    pub confusion: bool,
    pub drift: bool,
    /// The units coders differed on, with their words and the agreed codes.
    pub disagreements: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub title: String,
    /// The writer's own opening, a paragraph to a line.
    #[serde(default)]
    pub opening: String,
    /// Today, as 2026-12-26.
    pub date: String,
    pub parts: Parts,
    /// The size of the moving window for drift.
    pub window: usize,
    /// The coefficient the log follows.
    #[serde(default)]
    pub follow: Option<Coefficient>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Format {
    Docx,
    Pdf,
    Html,
    Csv,
    Json,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum Block {
    /// Level 2 or 3; the title is level 1.
    Heading { level: u8, text: String },
    Paragraph { text: String },
    /// Facts about a round, in small type.
    Aside { text: String },
    Caution { text: String },
    Table { number: usize, title: String, header: Vec<String>, rows: Vec<Vec<String>>, note: String },
    Figure { number: usize, title: String, alt: String, svg: String },
    Reference { text: String },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub(crate) struct Document {
    pub title: String,
    pub subtitle: String,
    pub blocks: Vec<Block>,
}

/// `2026-12-26` as December 26, 2026. Anything else stays as it is.
fn day(date: &str) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts[..] else { return date.into() };
    match (month.parse::<usize>().ok().and_then(|m| MONTHS.get(m.wrapping_sub(1))), day.parse::<u8>()) {
        (Some(m), Ok(d)) => format!("{m} {d}, {year}"),
        _ => date.into(),
    }
}

/// Adds tables and figures under one running count of each.
#[derive(Default)]
struct Writer {
    blocks: Vec<Block>,
    tables: usize,
    figures: usize,
}

impl Writer {
    fn heading(&mut self, level: u8, text: impl Into<String>) {
        self.blocks.push(Block::Heading { level, text: text.into() });
    }
    fn paragraph(&mut self, text: impl Into<String>) {
        self.blocks.push(Block::Paragraph { text: text.into() });
    }
    fn caution(&mut self, text: impl Into<String>) {
        self.blocks.push(Block::Caution { text: text.into() });
    }
    fn table(&mut self, title: impl Into<String>, header: &[&str], rows: Vec<Vec<String>>, note: impl Into<String>) {
        self.tables += 1;
        self.blocks.push(Block::Table { number: self.tables, title: title.into(), header: header.iter().map(|h| h.to_string()).collect(), rows, note: note.into() });
    }
    fn figure(&mut self, title: impl Into<String>, alt: String, svg: String) {
        self.figures += 1;
        self.blocks.push(Block::Figure { number: self.figures, title: title.into(), alt, svg });
    }
}

const NONE: &str = "—";

/// A coefficient's name in title case, for a table or figure title.
fn titled(c: Coefficient) -> String {
    let word = |w: &str| if ["with", "of", "and", "for"].contains(&w) { w.into() } else { w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect::<String>() };
    c.name().split(' ').map(word).collect::<Vec<_>>().join(" ")
}

fn value(c: Coefficient, x: Option<f64>) -> String {
    match x {
        None => "Undefined".into(),
        Some(x) if c == Coefficient::PercentAgreement => percent(x),
        Some(x) => in_print(x),
    }
}

fn interval(c: Coefficient, i: Option<&Interval>) -> String {
    i.map_or(NONE.into(), |i| if c == Coefficient::PercentAgreement { format!("{} to {}", percent(i.low), percent(i.high)) } else { format!("[{}, {}]", in_print(i.low), in_print(i.high)) })
}

pub(crate) fn document(p: &Project, plan: &Plan) -> Result<Document, String> {
    let mut w = Writer::default();
    plan.opening.lines().map(str::trim).filter(|l| !l.is_empty()).for_each(|l| w.paragraph(l));
    let mut references: Vec<String> = Vec::new();
    if plan.parts.log {
        reliability_log(&mut w, p, plan);
    }
    for r in &p.rounds {
        round(&mut w, r, p.threshold, plan, &mut references)?;
    }
    for c in &p.passages {
        passage_check(&mut w, c, plan, &mut references)?;
    }
    if !references.is_empty() {
        references.sort();
        references.dedup();
        w.heading(2, if references.len() == 1 { "Reference" } else { "References" });
        w.blocks.extend(references.into_iter().map(|text| Block::Reference { text }));
    }
    let title = if plan.title.trim().is_empty() { "Reliability report".into() } else { plan.title.trim().to_string() };
    let made = format!("{} · Made with Prism Reliability {}", day(&plan.date), env!("CARGO_PKG_VERSION"));
    Ok(Document { title, subtitle: made, blocks: w.blocks })
}

fn reliability_log(w: &mut Writer, p: &Project, plan: &Plan) {
    let Some(l) = log(p, plan.follow, in_print) else { return };
    w.heading(2, "Reliability over the rounds");
    let name = titled(l.coefficient);
    let several = l.rows.windows(2).any(|x| x[0].confidence != x[1].confidence);
    let rows = p
        .rounds
        .iter()
        .zip(&l.rows)
        .map(|(r, x)| {
            let d = &r.details;
            let mut limits = interval(l.coefficient, x.interval.as_ref());
            if several && x.interval.is_some() {
                limits = format!("{}% {limits}", level(x.confidence));
            }
            let mut row = vec![d.name.clone(), if d.date.is_empty() { NONE.into() } else { day(&d.date) }, if d.codebook.is_empty() { NONE.into() } else { d.codebook.clone() }];
            row.extend([x.units.to_string(), x.percent_words(), x.value.map_or(NONE.into(), in_print), limits, x.change.map_or(NONE.into(), |c| format!("{}{}", if c > 0.0 { "+" } else { "" }, in_print(c)))]);
            if p.threshold.is_some() {
                row.push(match (x.value, x.below) {
                    (None, _) => NONE.into(),
                    (_, true) => "Yes".into(),
                    _ => "No".into(),
                });
            }
            row
        })
        .collect();
    let limits = if several { "CI".to_string() } else { format!("{}% CI", level(l.rows[0].confidence)) };
    let mut header = vec!["Round", "Date", "Codebook", "Units", "Percent agreement", "Value", &limits, "Change"];
    if p.threshold.is_some() {
        header.push("Below threshold");
    }
    let mut note = "CI = confidence interval. Change is from the round before.".to_string();
    if let Some(t) = p.threshold {
        note += &format!(" The threshold, {}, was set by the research team.", in_print(t));
    }
    w.table(format!("{name} for Each Round"), &header, rows, note);
    if l.rows.iter().filter(|r| r.value.is_some()).count() > 1 {
        w.figure(format!("{name} Over the Rounds"), l.alt, l.svg);
    }
    if !l.changes.is_empty() {
        w.paragraph(l.changes.join(" "));
    }
    l.cautions.into_iter().for_each(|c| w.caution(c));
    if l.codes.len() > 1 && p.rounds.len() > 1 {
        let mut header = vec!["Code"];
        header.extend(p.rounds.iter().map(|r| r.details.name.as_str()));
        let rows = l.codes.iter().map(|c| std::iter::once(c.name.clone()).chain(c.alphas.iter().map(|a| a.map_or(NONE.into(), in_print))).collect()).collect();
        w.table("Krippendorff's Alpha for Each Code in Each Round", &header, rows, "Each code is compared with all the others together. A dash marks a code that was not used, or whose alpha is undefined.");
    }
}

/// A round's name and what is known about it.
fn about(w: &mut Writer, d: &Details, source: &Source, coders: &[String]) {
    w.heading(2, &d.name);
    let mut facts = Vec::new();
    if !d.date.is_empty() {
        facts.push(format!("Coded {}", day(&d.date)));
    }
    if !d.codebook.is_empty() {
        facts.push(format!("Codebook {}", d.codebook));
    }
    facts.push(format!("Data: {}", source.name()));
    facts.push(format!("Coders: {}", coders.join(", ")));
    w.blocks.push(Block::Aside { text: facts.join(" · ") });
    d.note.lines().map(str::trim).filter(|l| !l.is_empty()).for_each(|l| w.paragraph(l));
    let models = source.models(coders);
    if !models.is_empty() {
        w.caution(format!("{} {} an AI model. Agreement with a model is not reliability between people.", models.join(" and "), if models.len() == 1 { "is" } else { "are each" }));
    }
}

/// Agreement on where passages start and stop. It has no log, confusion matrix or drift.
fn passage_check(w: &mut Writer, c: &PassageCheck, plan: &Plan, references: &mut Vec<String>) -> Result<(), String> {
    let (d, x, s) = (&c.details, &c.report, &c.positions.settings);
    let parts = &plan.parts;
    if !(parts.write_up || parts.coefficients || parts.categories || parts.pairs || parts.disagreements) {
        return Ok(());
    }
    about(w, d, &c.source, &x.coders);
    let print = |v: Option<f64>| v.map_or("Undefined".into(), in_print);
    let limits = |i: Option<&Interval>| i.map_or(NONE.into(), |i| format!("[{}, {}]", in_print(i.low), in_print(i.high)));
    let level = format!("{}% bootstrap CI", level(s.confidence));
    if parts.write_up {
        match passages::paragraph(x, s) {
            Ok(text) => {
                w.paragraph(text);
                references.push(passages::REFERENCE.into());
            }
            Err(why) => w.caution(why),
        }
    }
    if parts.coefficients {
        let above = s.minimum.map(|m| format!("Above {}", apa::minimum(m)));
        let mut header = vec!["Coefficient", "Symbol", "Value", &level];
        header.extend(above.as_deref());
        let rows = x
            .values
            .iter()
            .map(|v| {
                let mut row = vec![v.measure.name().to_string(), v.measure.symbol().into(), print(v.value), limits(v.bootstrap.as_ref())];
                if above.is_some() {
                    row.push(v.against.as_ref().map_or(NONE.into(), |a| format!("{}: {}", if a.above(s.confidence) { "Yes" } else { "Not shown" }, apa::tested(a))));
                }
                row
            })
            .collect();
        let mut note = if x.values.iter().any(|v| v.bootstrap.is_some()) {
            format!("CI = confidence interval, from {} of documents, with seed {}.", plural(s.replications, "resample"), s.seed)
        } else {
            format!("CI = confidence interval. An interval needs at least {} documents.", passages::FEWEST_FOR_INTERVAL)
        };
        if let Some(why) = x.values.iter().filter(|v| v.measure != Measure::Marking).find_map(|v| v.undefined_because.as_ref()) {
            note += &format!(" {why}");
        }
        w.table(format!("Agreement on Passages in {}", d.name), &header, rows, note);
    }
    if parts.categories {
        let mut header = vec!["Code".to_string()];
        header.extend(x.coders.iter().map(|c| format!("Passages by {c}")));
        header.extend(["Alpha".into(), level.clone()]);
        let rows = x.by_code.iter().map(|k| std::iter::once(x.codes[k.code].clone()).chain(k.passages.iter().map(usize::to_string)).chain([print(k.value), limits(k.bootstrap.as_ref())]).collect()).collect();
        w.table(format!("Agreement on the Passages of Each Code in {}", d.name), &header.iter().map(String::as_str).collect::<Vec<_>>(), rows, "Each code is taken alone: a stretch has it or does not.");
    }
    if parts.pairs && x.pairs.len() > 1 {
        let mut header = vec!["Coders", "Documents"];
        header.extend(Measure::ALL.map(Measure::name));
        let rows = x.pairs.iter().map(|p| [format!("{} and {}", x.coders[p.first], x.coders[p.second]), p.documents.to_string()].into_iter().chain(p.values.map(print)).collect()).collect();
        w.table(format!("Each Pair of Coders for Passages in {}", d.name), &header, rows, "Documents are those both coded.");
    }
    if parts.disagreements {
        if x.differences.is_empty() {
            w.paragraph("Coders marked the same stretches and gave them the same codes.");
            return Ok(());
        }
        let documents = c.request()?.documents;
        let mut header = vec!["Document", "From", "To", "Text"];
        header.extend(x.coders.iter().map(String::as_str));
        let rows = x
            .differences
            .iter()
            .map(|q| {
                let from = &documents[q.document];
                let (start, end) = c.positions.shown(q.start, q.end);
                let mut row = vec![from.id.clone(), place(start), place(end), passages::words(from, q.start, q.end).unwrap_or_default()];
                row.extend(q.codes.iter().map(|k| match k {
                    None => NONE.into(),
                    Some(k) if k.is_empty() => "Not marked".into(),
                    Some(k) => k.iter().map(|&k| x.codes[k].as_str()).collect::<Vec<_>>().join("; "),
                }));
                row
            })
            .collect();
        w.table(format!("Stretches Where Coders Differed in {}", d.name), &header, rows, "A dash marks a coder who did not code the document.");
    }
    Ok(())
}

fn round(w: &mut Writer, r: &Round, threshold: Option<f64>, plan: &Plan, references: &mut Vec<String>) -> Result<(), String> {
    let (d, x, s) = (&r.details, &r.report, &r.mapping.settings);
    let parts = &plan.parts;
    if !(parts.write_up || parts.coefficients || parts.categories || parts.pairs || parts.confusion || parts.drift || parts.disagreements) {
        return Ok(());
    }
    about(w, d, &r.source, &x.coders);

    if parts.write_up {
        let convention = conventions::default_for(r.lead).filter(|_| r.described);
        match apa::paragraph(x, s, r.lead, convention.as_ref()) {
            Ok(text) => {
                w.paragraph(text);
                references.extend(convention.map(|c| c.citation));
            }
            Err(why) => w.caution(why),
        }
    }
    if let Some(c) = x.caution().filter(|_| parts.write_up || parts.coefficients) {
        w.caution(c);
    }
    let confidence = format!("{}% ", level(s.confidence));
    if parts.coefficients {
        let formula = x.values.iter().any(|v| v.formula.is_some());
        let (bootstrap, by_formula) = (format!("{confidence}bootstrap CI"), format!("{confidence}formula CI"));
        let mut header = vec!["Coefficient", "Value", &bootstrap];
        if formula {
            header.push(&by_formula);
        }
        let above = s.minimum.map(|m| format!("Above {}", apa::minimum(m)));
        header.extend(above.as_deref());
        header.push("Units");
        let rows = x
            .values
            .iter()
            .map(|v| {
                let mut row = vec![v.coefficient.name().to_string(), value(v.coefficient, v.value), interval(v.coefficient, v.bootstrap.as_ref())];
                if formula {
                    row.push(interval(v.coefficient, v.formula.as_ref()));
                }
                if above.is_some() {
                    row.push(v.against.as_ref().map_or(NONE.into(), |a| format!("{}: {}", if a.above(s.confidence) { "Yes" } else { "Not shown" }, apa::tested(a))));
                }
                row.push(v.units.to_string());
                row
            })
            .collect();
        let mut note = format!("CI = confidence interval. Bootstrap intervals are percentile intervals from {} of units, with seed {}.", plural(s.replications, "resample"), s.seed);
        if formula {
            note += if x.values.iter().any(|v| v.coefficient.is_icc()) { " Formula intervals come from the F distribution, or Fisher's z for Pearson's correlation." } else { " Formula intervals use the asymptotic standard error." };
        }
        if let Some(m) = s.minimum {
            note += &format!(" The minimum, {}, was set by the research team. Tests are one-sided, at the {} level.", apa::minimum(m), apa::minimum(1.0 - s.confidence));
        }
        if x.values.iter().any(|v| v.coefficient.is_correlation()) {
            note += " A correlation shows association, not agreement.";
        }
        w.table(format!("Agreement in {}", d.name), &header, rows, note);
    }
    let codes = x.several || x.code.is_some();
    if parts.categories && !x.by_category.is_empty() {
        let rows = x
            .by_category
            .iter()
            .map(|c| {
                vec![
                    x.codes[c.category].clone(),
                    c.ratings.to_string(),
                    c.specific_agreement.map_or(NONE.into(), percent),
                    c.alpha.map_or("Undefined".into(), in_print),
                    interval(Coefficient::KrippendorffAlpha, c.bootstrap.as_ref()),
                ]
            })
            .collect();
        let limits = format!("{confidence}bootstrap CI");
        let against = if codes { "Alpha compares whether each code was applied or not." } else { "Alpha compares each category with all the others together." };
        let note = format!("Matched is how often another coder of the same unit chose the category too. {against}");
        w.table(format!("Reliability of Each {} in {}", if codes { "Code" } else { "Category" }, d.name), &[if codes { "Code" } else { "Category" }, "Ratings", "Matched", "Krippendorff's alpha", &limits], rows, note);
    }
    if parts.pairs && x.pairs.len() > 1 {
        let mut header = vec!["Coders", "Units", "Percent agreement"];
        header.extend(x.pairs[0].values.iter().map(|v| v.coefficient.name()));
        let rows = x
            .pairs
            .iter()
            .map(|p| {
                let mut row = vec![format!("{} and {}", x.coders[p.first], x.coders[p.second]), p.units.to_string(), p.percent_agreement.map_or(NONE.into(), percent)];
                row.extend(p.values.iter().map(|v| value(v.coefficient, v.value)));
                row
            })
            .collect();
        w.table(format!("Each Pair of Coders in {}", d.name), &header, rows, "Units are those both coders rated.");
    }
    if parts.confusion {
        for p in x.pairs.iter().filter(|p| !p.confusion.is_empty()) {
            let (a, b) = (&x.coders[p.first], &x.coders[p.second]);
            let corner = format!("{a} ↓ {b} →");
            let mut header = vec![corner.as_str()];
            header.extend(x.categories.iter().map(String::as_str));
            let rows = p.confusion.iter().zip(&x.categories).map(|(row, c)| std::iter::once(c.clone()).chain(row.iter().map(usize::to_string)).collect()).collect();
            w.table(format!("Units by the Categories {a} and {b} Chose in {}", d.name), &header, rows, format!("Rows are {a}'s ratings and columns are {b}'s. Units on the diagonal are agreements."));
        }
    }
    if parts.drift {
        w.heading(3, "Coder drift");
        match follow(&r.request()?, r.lead, plan.window, threshold, in_print) {
            Ok(f) => {
                w.paragraph(format!("The figure follows {} over a moving window of {}, in the order of the file. {}", r.lead.name(), plural(f.size, "unit"), f.findings.join(" ")));
                w.figure(format!("{} Along {}", titled(r.lead), d.name), f.alt, f.svg);
                w.paragraph("Neighboring windows share most of their units, and a window this small rises and falls by chance. A dip is a reason to look at those units, not proof of drift.");
            }
            Err(why) => w.caution(why),
        }
    }
    if parts.disagreements {
        disagreements(w, r)?;
    }
    Ok(())
}

fn disagreements(w: &mut Writer, r: &Round) -> Result<(), String> {
    let x = &r.report;
    if x.disagreements.is_empty() {
        w.paragraph("Coders gave the same rating to every unit they both rated.");
        return Ok(());
    }
    let units = r.request()?.units;
    let held = r.source.resolutions(&r.mapping);
    let agreed = |u: usize| r.decided.get(&u).or(held.get(u)).cloned().unwrap_or_default();
    let words = x.disagreements.iter().any(|d| units[d.unit].text.is_some());
    // An agreed code is for the whole unit, so a report on one code alone has none.
    let settled = x.code.is_none() && x.disagreements.iter().any(|d| agreed(d.unit) != Default::default());
    let mut header = vec!["Unit"];
    if words {
        header.push("Text");
    }
    header.extend(x.coders.iter().map(String::as_str));
    if settled {
        header.extend(["Agreed code", "Reason"]);
    }
    let rows = x
        .disagreements
        .iter()
        .map(|d| {
            let mut row = vec![units[d.unit].id.clone()];
            if words {
                row.push(units[d.unit].text.clone().unwrap_or_default());
            }
            row.extend(d.ratings.iter().map(|c| c.map_or("No rating".into(), |c| x.categories[c].clone())));
            if settled {
                let a = agreed(d.unit);
                row.extend([if a.code.is_empty() { "Not decided".into() } else { a.code }, a.reason]);
            }
            row
        })
        .collect();
    w.table(format!("Units Where Coders Differed in {}", r.details.name), &header, rows, if settled { "Agreed codes were settled after coding. The coefficients come from the coders' own ratings." } else { "" });
    Ok(())
}

/// Every number of the chosen rounds, one to a row, for a spreadsheet or statistics program.
fn numbers(p: &Project) -> Result<Vec<u8>, String> {
    let columns = ["Round", "Date", "Codebook", "Measurement", "Compared code", "Result", "Name", "Measure", "Value", "Low", "High", "Confidence", "Interval", "Units"];
    let mut rows = Vec::new();
    for r in &p.rounds {
        let x = &r.report;
        let measurement = match x.measurement {
            Measurement::Nominal => "nominal",
            Measurement::Ordinal => "ordinal",
            Measurement::Interval => "interval",
            Measurement::Ratio => "ratio",
        };
        let mut add = |result: &str, name: &str, measure: &str, value: Option<f64>, limits: Option<(&Interval, &str)>, units: usize| {
            let number = |x: Option<f64>| x.map(|x| x.to_string()).unwrap_or_default();
            let mut row = vec![r.details.name.clone(), r.details.date.clone(), r.details.codebook.clone(), measurement.into(), x.code.clone().unwrap_or_default(), result.into(), name.into(), measure.into(), number(value)];
            row.extend([number(limits.map(|l| l.0.low)), number(limits.map(|l| l.0.high)), limits.map(|_| r.mapping.settings.confidence.to_string()).unwrap_or_default(), limits.map(|l| l.1.into()).unwrap_or_default(), units.to_string()]);
            rows.push(row);
        };
        for v in &x.values {
            // Both intervals, on rows of their own, where a coefficient has two.
            let both: Vec<_> = v.bootstrap.iter().map(|i| (i, "bootstrap")).chain(v.formula.iter().map(|i| (i, "formula"))).collect();
            if both.is_empty() {
                add("Coefficient", "All units", v.coefficient.name(), v.value, None, v.units);
            }
            for limits in both {
                add("Coefficient", "All units", v.coefficient.name(), v.value, Some(limits), v.units);
            }
            if let Some(a) = &v.against {
                let what = if a.test == Test::Bootstrap { "share of resamples below" } else { "one-sided p for above" };
                add("Coefficient", "All units", &format!("{}: {what} {}", v.coefficient.name(), a.minimum), Some(a.p), None, v.units);
            }
        }
        for c in &x.by_category {
            let name = &x.codes[c.category];
            add("Category", name, "Ratings", Some(c.ratings as f64), None, x.units_compared);
            add("Category", name, "Matched by another coder", c.specific_agreement, None, x.units_compared);
            add("Category", name, "Krippendorff's alpha against the rest", c.alpha, c.bootstrap.as_ref().map(|i| (i, "bootstrap")), x.units_compared);
        }
        for q in &x.pairs {
            let name = format!("{} and {}", x.coders[q.first], x.coders[q.second]);
            add("Pair", &name, Coefficient::PercentAgreement.name(), q.percent_agreement, None, q.units);
            for v in &q.values {
                add("Pair", &name, v.coefficient.name(), v.value, None, q.units);
            }
        }
    }
    for c in &p.passages {
        let x = &c.report;
        let number = |x: Option<f64>| x.map(|x| x.to_string()).unwrap_or_default();
        let mut add = |result: &str, name: &str, measure: &str, value: Option<f64>, i: Option<&Interval>, documents: usize| {
            let mut row = vec![c.details.name.clone(), c.details.date.clone(), c.details.codebook.clone(), "nominal".into(), String::new(), result.into(), name.into(), measure.into(), number(value)];
            row.extend([number(i.map(|i| i.low)), number(i.map(|i| i.high)), i.map(|_| c.positions.settings.confidence.to_string()).unwrap_or_default(), i.map(|_| "bootstrap".into()).unwrap_or_default(), documents.to_string()]);
            rows.push(row);
        };
        for v in &x.values {
            add("Passages", "All documents", v.measure.name(), v.value, v.bootstrap.as_ref(), x.compared);
            if let Some(a) = &v.against {
                add("Passages", "All documents", &format!("{}: share of resamples below {}", v.measure.name(), a.minimum), Some(a.p), None, x.compared);
            }
        }
        add("Passages", "All documents", "Share of the length where two coders did the same", Some(x.same), None, x.compared);
        for k in &x.by_code {
            add("Passages of one code", &x.codes[k.code], "Alpha for this code alone", k.value, k.bootstrap.as_ref(), x.compared);
        }
        for q in &x.pairs {
            for (m, v) in Measure::ALL.into_iter().zip(q.values) {
                add("Passages, pair", &format!("{} and {}", x.coders[q.first], x.coders[q.second]), m.name(), v, None, q.documents);
            }
        }
    }
    to_csv(&Sheet { columns: columns.map(String::from).to_vec(), rows, ..Sheet::default() })
}

/// The full results of the chosen rounds, without the words of any unit.
fn json(p: &Project, plan: &Plan) -> Result<Vec<u8>, String> {
    #[derive(Serialize)]
    struct One<'a> {
        #[serde(flatten)]
        details: &'a crate::Details,
        data: &'a str,
        settings: &'a prism_reliability_core::Settings,
        report: &'a prism_reliability_core::Report,
    }
    #[derive(Serialize)]
    struct All<'a> {
        format: u32,
        made_by: String,
        title: &'a str,
        date: &'a str,
        threshold: Option<f64>,
        rounds: Vec<One<'a>>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        passages: Vec<Passages<'a>>,
    }
    #[derive(Serialize)]
    struct Passages<'a> {
        #[serde(flatten)]
        details: &'a crate::Details,
        data: &'a str,
        settings: &'a prism_reliability_core::Settings,
        report: &'a passages::Report,
    }
    let passages = p.passages.iter().map(|c| Passages { details: &c.details, data: c.source.name(), settings: &c.positions.settings, report: &c.report }).collect();
    let rounds = p.rounds.iter().map(|r| One { details: &r.details, data: r.source.name(), settings: &r.mapping.settings, report: &r.report }).collect();
    serde_json::to_vec_pretty(&All { format: crate::FORMAT, made_by: format!("Prism Reliability {}", env!("CARGO_PKG_VERSION")), title: &plan.title, date: &plan.date, threshold: p.threshold, rounds, passages }).map_err(|e| e.to_string())
}

/// The report on every round of `p`. CSV and JSON hold all the numbers, whatever parts are chosen.
pub fn write(p: &Project, plan: &Plan, format: Format) -> Result<Vec<u8>, String> {
    if p.rounds.is_empty() && p.passages.is_empty() {
        return Err("Choose at least one round for the report.".into());
    }
    match format {
        Format::Csv => numbers(p),
        Format::Json => json(p, plan),
        Format::Html => Ok(html::write(&document(p, plan)?).into_bytes()),
        Format::Docx => docx::write(&document(p, plan)?),
        Format::Pdf => pdf::write(&document(p, plan)?),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn days_are_written_out() {
        assert_eq!(["2026-12-06", "", "last week", "2026-13-01"].map(super::day), ["December 6, 2026", "", "last week", "2026-13-01"]);
    }
}
