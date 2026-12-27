//! Agreement on where coders start and stop a passage, and on the code they give it.
//!
//! The coefficients are the alphas for unitizing of Krippendorff, Mathet, Bouvry and Widlöcher (2016), On the reliability
//! of unitizing textual continua: Further developments, Quality & Quantity, 50(6), 2347–2364,
//! https://doi.org/10.1007/s11135-015-0266-1. They compare every stretch of a document between every two coders, whether
//! a coder marked it or not, so nothing has to be matched up first. Several documents are laid end to end, and no passage
//! crosses from one to the next.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{apa, bootstrap, Against, Interval, Settings, Test};

/// With fewer documents than this, resampling them says too little for an interval.
pub const FEWEST_FOR_INTERVAL: usize = 5;

pub const CITE: &str = "Krippendorff et al. (2016)";
pub const REFERENCE: &str = "Krippendorff, K., Mathet, Y., Bouvry, S., & Widlöcher, A. (2016). On the reliability of unitizing textual continua: Further developments. Quality & Quantity, 50(6), 2347–2364. https://doi.org/10.1007/s11135-015-0266-1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passage {
    /// The coder's and the code's place in the request.
    pub coder: usize,
    pub code: usize,
    /// From the start up to, and not including, the end, in characters, seconds or any other even measure.
    pub start: f64,
    pub end: f64,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    /// Its full length. Without one it is taken to stop where the last passage ends.
    #[serde(default)]
    pub length: Option<f64>,
    /// Coders who went through it and marked nothing. Those with a passage in it need not be listed.
    #[serde(default)]
    pub coders: Vec<usize>,
    pub passages: Vec<Passage>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub coders: Vec<String>,
    pub codes: Vec<String>,
    pub documents: Vec<Document>,
    #[serde(default)]
    pub settings: Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    /// Where passages are and which code each has, together (their uα for nominal data).
    Overall,
    /// Marked or not marked, whatever the code (their binary |uα).
    Marking,
    /// The codes, only where two coders both marked something (their cuα for nominal data).
    Coding,
}

impl Measure {
    pub const ALL: [Measure; 3] = [Measure::Overall, Measure::Marking, Measure::Coding];

    pub fn name(self) -> &'static str {
        match self {
            Measure::Overall => "Alpha for passages and their codes",
            Measure::Marking => "Alpha for what was marked",
            Measure::Coding => "Alpha for the codes where both marked",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Measure::Overall => "uα",
            Measure::Marking => "|uα",
            Measure::Coding => "cuα",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Value {
    pub measure: Measure,
    pub value: Option<f64>,
    pub undefined_because: Option<String>,
    pub bootstrap: Option<Interval>,
    pub undefined_resamples: usize,
    pub against: Option<Against>,
}

/// One code against everything else, marked or not. It stands even where passages with different codes overlap.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeValue {
    pub code: usize,
    /// How many passages each coder gave it, in the documents compared.
    pub passages: Vec<usize>,
    pub value: Option<f64>,
    pub bootstrap: Option<Interval>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairValue {
    pub first: usize,
    pub second: usize,
    /// Documents both coded.
    pub documents: usize,
    /// In the order of [`Measure::ALL`].
    pub values: [Option<f64>; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentValue {
    pub id: String,
    pub length: f64,
    /// Whether the length was given, and not taken from the last passage.
    pub length_given: bool,
    pub coders: Vec<usize>,
    /// The first measure that is defined for the data as a whole, for this document alone.
    pub value: Option<f64>,
}

/// A stretch where coders differ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Difference {
    pub document: usize,
    pub start: f64,
    pub end: f64,
    /// Each coder's codes there. Empty where they marked nothing, and `None` where they did not code the document.
    pub codes: Vec<Option<Vec<usize>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub version: String,
    pub coders: Vec<String>,
    pub codes: Vec<String>,
    pub documents: Vec<DocumentValue>,
    /// Documents that at least two coders coded. The others are not used.
    pub compared: usize,
    pub passages: usize,
    /// Places where one coder gave the same stretch two different codes.
    pub overlaps: usize,
    /// Passages joined to another by the same coder with the same code, because the two overlap.
    pub joined: usize,
    /// The share of the length where two coders did the same, averaged over pairs. It ignores chance.
    pub same: f64,
    pub values: Vec<Value>,
    pub by_code: Vec<CodeValue>,
    pub pairs: Vec<PairValue>,
    pub differences: Vec<Difference>,
}

/// What a coefficient needs from one document. Documents add up.
#[derive(Debug, Clone, Default)]
struct Sums {
    /// All that is compared, each coder's length counted once.
    total: f64,
    /// Where the pairs match.
    matched: f64,
    /// The share of comparisons that a unit would have with itself, which chance must not count.
    own: f64,
    /// By category. The last is "not marked", where that is one.
    margin: Vec<f64>,
}

impl Sums {
    fn new(categories: usize) -> Sums {
        Sums { margin: vec![0.0; categories], ..Sums::default() }
    }

    fn add(&mut self, other: &Sums) {
        self.total += other.total;
        self.matched += other.matched;
        self.own += other.own;
        self.margin.iter_mut().zip(&other.margin).for_each(|(a, b)| *a += b);
    }

    /// One minus the observed over the expected disagreement. The three measures share this form.
    fn alpha(&self) -> Option<f64> {
        let t = self.total;
        if t <= 0.0 {
            return None;
        }
        let expected = t * t - self.margin.iter().map(|m| m * m).sum::<f64>();
        (expected > 1e-9 * t * t).then(|| 1.0 - (t - self.own / t) * (t - self.matched) / expected)
    }
}

fn total<'a>(categories: usize, of: impl Iterator<Item = &'a Sums>) -> Sums {
    let mut all = Sums::new(categories);
    of.for_each(|s| all.add(s));
    all
}

/// A coder's passage as a category over a stretch.
#[derive(Debug, Clone, Copy)]
struct Span {
    start: f64,
    end: f64,
    category: usize,
}

/// The cut points of all coders' spans, from 0 to the length.
fn cuts(spans: &[Vec<Span>], length: f64) -> Vec<f64> {
    let mut c: Vec<f64> = spans.iter().flatten().flat_map(|s| [s.start, s.end]).chain([0.0, length]).collect();
    c.sort_by(f64::total_cmp);
    c.dedup();
    c
}

/// The sums of one document for everything (marked or not), and for only what two coders both marked. Each coder's
/// spans are in order and do not overlap. `categories` leaves out "not marked", which is put last.
fn sums(spans: &[Vec<Span>], length: f64, categories: usize) -> (Sums, Sums) {
    let m = spans.len();
    let others = (m - 1) as f64;
    let (mut all, mut both) = (Sums::new(categories + 1), Sums::new(categories));
    all.total = m as f64 * length;
    for coder in spans {
        let marked: f64 = coder.iter().map(|s| s.end - s.start).sum();
        // An unmarked stretch has no parts of its own, so it counts by its length and a passage by its square.
        all.own += length - marked + coder.iter().map(|s| (s.end - s.start).powi(2)).sum::<f64>();
    }
    // How much of each span each other coder also marked.
    let mut shared: Vec<Vec<Vec<f64>>> = spans.iter().map(|s| vec![vec![0.0; m]; s.len()]).collect();
    let mut at = vec![0; m];
    for w in cuts(spans, length).windows(2) {
        let (start, d) = (w[0], w[1] - w[0]);
        let here: Vec<Option<usize>> = (0..m)
            .map(|i| {
                while spans[i].get(at[i]).is_some_and(|s| s.end <= start) {
                    at[i] += 1;
                }
                spans[i].get(at[i]).filter(|s| s.start <= start).map(|_| at[i])
            })
            .collect();
        let mut counts = vec![0.0; categories + 1];
        for (i, s) in here.iter().enumerate() {
            counts[s.map_or(categories, |s| spans[i][s].category)] += 1.0;
            if let Some(s) = s {
                (0..m).filter(|&j| j != i && here[j].is_some()).for_each(|j| shared[i][*s][j] += d);
            }
        }
        let marked = m as f64 - counts[categories];
        for (c, n) in counts.iter().enumerate() {
            let pairs = n * (n - 1.0) * d / others;
            all.margin[c] += n * d;
            all.matched += pairs;
            if c < categories {
                both.margin[c] += n * (marked - 1.0) * d / others;
                both.matched += pairs;
            }
        }
    }
    both.total = both.margin.iter().sum();
    both.own = shared.iter().flatten().flatten().map(|x| x * x).sum::<f64>() / others;
    (all, both)
}

/// Joins spans that overlap, or gives them back in order. The second is how many were joined to another.
fn join(mut spans: Vec<Span>) -> (Vec<Span>, usize) {
    spans.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.end.total_cmp(&b.end)));
    let mut out: Vec<Span> = Vec::new();
    let before = spans.len();
    for s in spans {
        match out.last_mut() {
            Some(l) if s.start < l.end => l.end = l.end.max(s.end),
            _ => out.push(s),
        }
    }
    let joined = before - out.len();
    (out, joined)
}

/// A document at least two coders coded, with each coder's passages by code.
struct Coded {
    place: usize,
    length: f64,
    coders: Vec<usize>,
    /// For each of `coders`, each code's spans, joined where they overlap.
    by_code: Vec<Vec<Vec<Span>>>,
}

impl Coded {
    /// One coder's passages of every code. `None` if two with different codes overlap.
    fn flat(&self, i: usize) -> Option<Vec<Span>> {
        let mut all: Vec<Span> = self.by_code[i].iter().flatten().copied().collect();
        all.sort_by(|a, b| a.start.total_cmp(&b.start));
        all.windows(2).all(|w| w[0].end <= w[1].start).then_some(all)
    }

    /// Everything one coder marked, whatever its code. Passages that only touch stay two.
    fn marked(&self, i: usize) -> Vec<Span> {
        join(self.by_code[i].iter().flatten().map(|s| Span { category: 0, ..*s }).collect()).0
    }

    /// The sums for the three measures among the coders at these places. The first and last need codes that never overlap.
    fn measures(&self, who: &[usize], codes: usize, clean: bool) -> [Sums; 3] {
        let marking = sums(&who.iter().map(|&i| self.marked(i)).collect::<Vec<_>>(), self.length, 1).0;
        let (overall, coding) = match clean {
            true => sums(&who.iter().map(|&i| self.flat(i).unwrap_or_default()).collect::<Vec<_>>(), self.length, codes),
            false => (Sums::new(codes + 1), Sums::new(codes)),
        };
        [overall, marking, coding]
    }
}

fn check(r: &Request) -> Result<(), String> {
    if r.coders.len() < 2 {
        return Err("Agreement needs at least two coders.".into());
    }
    let s = &r.settings;
    if !(s.confidence > 0.0 && s.confidence < 1.0) {
        return Err("The confidence level must be between 0 and 1.".into());
    }
    if s.minimum.is_some_and(|m| !(m > 0.0 && m < 1.0)) {
        return Err("The minimum must be above 0 and below 1.".into());
    }
    for d in &r.documents {
        if d.coders.iter().any(|c| *c >= r.coders.len()) || d.passages.iter().any(|p| p.coder >= r.coders.len() || p.code >= r.codes.len()) {
            return Err(format!("A passage in \"{}\" names a coder or a code that is not in the list.", d.id));
        }
        let place = |p: &Passage| format!("The passage from {} to {} in \"{}\"", p.start, p.end, d.id);
        if let Some(p) = d.passages.iter().find(|p| !(p.start.is_finite() && p.end.is_finite() && p.start >= 0.0)) {
            return Err(format!("{} does not have a usable start and end.", place(p)));
        }
        if let Some(p) = d.passages.iter().find(|p| p.end <= p.start) {
            return Err(format!("{} ends before it has any length.", place(p)));
        }
        if let Some(l) = d.length {
            if !(l.is_finite() && l > 0.0) {
                return Err(format!("The length of \"{}\" must be a number above 0.", d.id));
            }
            if let Some(p) = d.passages.iter().find(|p| p.end > l) {
                return Err(format!("{} goes past the document's length of {l}.", place(p)));
            }
        }
    }
    Ok(())
}

fn length(d: &Document) -> f64 {
    d.length.unwrap_or_else(|| d.passages.iter().map(|p| p.end).fold(0.0, f64::max))
}

pub fn analyze(r: &Request) -> Result<Report, String> {
    check(r)?;
    let codes = r.codes.len();
    let mut joined = 0;
    let mut documents = Vec::new();
    let mut coded: Vec<Coded> = Vec::new();
    for (place, d) in r.documents.iter().enumerate() {
        let coders: Vec<usize> = d.coders.iter().copied().chain(d.passages.iter().map(|p| p.coder)).collect::<BTreeSet<_>>().into_iter().collect();
        let length = length(d);
        documents.push(DocumentValue { id: d.id.clone(), length, length_given: d.length.is_some(), coders: coders.clone(), value: None });
        if coders.len() < 2 || length <= 0.0 {
            continue;
        }
        let by_code = coders
            .iter()
            .map(|&c| {
                (0..codes)
                    .map(|k| {
                        let (spans, n) = join(d.passages.iter().filter(|p| p.coder == c && p.code == k).map(|p| Span { start: p.start, end: p.end, category: k }).collect());
                        joined += n;
                        spans
                    })
                    .collect()
            })
            .collect();
        coded.push(Coded { place, length, coders, by_code });
    }
    if coded.is_empty() {
        return Err("No document was coded by two or more of these coders, so there is nothing to compare.".into());
    }

    let mut differences = Vec::new();
    let (mut same, mut whole, mut overlaps) = (0.0, 0.0, 0);
    for d in &coded {
        let (alike, twice) = compare(d, r.coders.len(), &mut differences);
        same += alike;
        overlaps += twice;
        whole += d.coders.len() as f64 * d.length;
    }
    let clean = overlaps == 0;

    let s = &r.settings;
    let everyone = |d: &Coded| (0..d.coders.len()).collect::<Vec<_>>();
    let each: Vec<[Sums; 3]> = coded.iter().map(|d| d.measures(&everyone(d), codes, clean)).collect();
    let sizes = [codes + 1, 2, codes];
    let resample = |of: &[&Sums], size: usize| {
        (of.len() >= FEWEST_FOR_INTERVAL).then(|| bootstrap::percentile(of.len(), s.replications, s.seed, s.confidence, |pick| total(size, pick.iter().map(|&i| of[i])).alpha())).flatten()
    };
    let values = Measure::ALL
        .into_iter()
        .enumerate()
        .map(|(k, measure)| {
            let of: Vec<&Sums> = each.iter().map(|x| &x[k]).collect();
            let value = total(sizes[k], of.iter().copied()).alpha();
            let undefined_because = value.is_none().then(|| {
                match measure {
                    _ if !clean && measure != Measure::Marking => "Some coders gave the same stretch two different codes, so there is no single code to compare there. Look at each code by itself instead.",
                    Measure::Coding if of.iter().all(|x| x.total <= 0.0) => "No two coders marked the same stretch.",
                    Measure::Coding => "Only one code was used where two coders both marked something, so agreement by chance cannot be told apart.",
                    _ => "Every coder marked all of it the same way, so agreement by chance cannot be told apart.",
                }
                .into()
            });
            let p = value.and_then(|_| resample(&of, sizes[k]));
            let against = s.minimum.zip(p.as_ref()).and_then(|(minimum, p)| Some(Against { minimum, test: Test::Bootstrap, p: p.below(minimum)? }));
            Value { measure, value, undefined_because, undefined_resamples: p.as_ref().map_or(0, |p| p.undefined), bootstrap: p.map(|p| Interval { low: p.low, high: p.high }), against }
        })
        .collect::<Vec<_>>();

    let first = values.iter().position(|v| v.value.is_some());
    for (d, x) in coded.iter().zip(&each) {
        documents[d.place].value = first.and_then(|k| x[k].alpha());
    }

    let by_code = (0..codes)
        .map(|k| {
            let of: Vec<Sums> = coded.iter().map(|d| sums(&d.by_code.iter().map(|c| c[k].iter().map(|s| Span { category: 0, ..*s }).collect()).collect::<Vec<_>>(), d.length, 1).0).collect();
            let of: Vec<&Sums> = of.iter().collect();
            let value = total(2, of.iter().copied()).alpha();
            let mut passages = vec![0; r.coders.len()];
            coded.iter().for_each(|d| d.coders.iter().zip(&d.by_code).for_each(|(&c, x)| passages[c] += x[k].len()));
            CodeValue { code: k, passages, value, bootstrap: value.and_then(|_| resample(&of, 2)).map(|p| Interval { low: p.low, high: p.high }) }
        })
        .collect();

    let mut pairs = Vec::new();
    for first in 0..r.coders.len() {
        for second in first + 1..r.coders.len() {
            let of: Vec<[Sums; 3]> = coded
                .iter()
                .filter_map(|d| {
                    let at = |c| d.coders.iter().position(|x| *x == c);
                    Some(d.measures(&[at(first)?, at(second)?], codes, clean))
                })
                .collect();
            pairs.push(PairValue { first, second, documents: of.len(), values: [0, 1, 2].map(|k| total(sizes[k], of.iter().map(|x| &x[k])).alpha()) });
        }
    }

    let passages = coded.iter().map(|d| r.documents[d.place].passages.len()).sum::<usize>() - joined;
    Ok(Report { version: env!("CARGO_PKG_VERSION").into(), coders: r.coders.clone(), codes: r.codes.clone(), documents, compared: coded.len(), passages, overlaps, joined, same: same / whole, values, by_code, pairs, differences })
}

/// Lists the stretches of a document where coders differ. Gives the length on which pairs did the same, and the number of
/// stretches a coder gave two codes.
fn compare(d: &Coded, coders: usize, out: &mut Vec<Difference>) -> (f64, usize) {
    let flat: Vec<Vec<Span>> = d.by_code.iter().map(|c| c.iter().flatten().copied().collect()).collect();
    let (mut alike, mut twice) = (0.0, 0);
    let mut before: Option<(Vec<Vec<usize>>, bool)> = None;
    for w in cuts(&flat, d.length).windows(2) {
        let here: Vec<Vec<usize>> = flat.iter().map(|c| c.iter().filter(|s| s.start <= w[0] && s.end >= w[1]).map(|s| s.category).collect()).collect();
        let equal = (0..here.len()).map(|i| (0..here.len()).filter(|&j| j != i && here[i] == here[j]).count()).sum::<usize>();
        alike += equal as f64 * (w[1] - w[0]) / (here.len() - 1) as f64;
        let differs = here.iter().any(|x| *x != here[0]);
        let same_as_before = before.as_ref().is_some_and(|b| b.0 == here);
        if !same_as_before {
            twice += here.iter().filter(|x| x.len() > 1).count();
        }
        if differs && same_as_before {
            out.last_mut().expect("the stretch before differed too").end = w[1];
        } else if differs {
            let mut codes = vec![None; coders];
            d.coders.iter().zip(&here).for_each(|(&c, x)| codes[c] = Some(x.clone()));
            out.push(Difference { document: d.place, start: w[0], end: w[1], codes });
        }
        before = Some((here, differs));
    }
    (alike, twice)
}

/// The words of a stretch, cut from a passage that covers it. `None` where no passage there says its words, or their
/// number does not match its start and end.
pub fn words(d: &Document, start: f64, end: f64) -> Option<String> {
    d.passages.iter().filter(|p| p.start <= start && p.end >= end).find_map(|p| {
        let text = p.text.as_deref()?;
        let (from, to, long) = ((start - p.start) as usize, (end - p.start) as usize, p.end - p.start);
        // Programs count characters as Unicode code points or as UTF-16 units.
        if text.chars().count() as f64 == long {
            return Some(text.chars().skip(from).take(to - from).collect());
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        (wide.len() as f64 == long).then(|| String::from_utf16_lossy(&wide[from..to]))
    })
}

/// `a`, `a and b`, `a, b, and c`.
fn listed(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [most @ .., last] => format!("{}, and {last}", most.join(", ")),
    }
}

/// The APA-style paragraph. An error says why there is nothing to report.
pub fn paragraph(r: &Report, s: &Settings) -> Result<String, String> {
    let lead = r.values.iter().find(|v| v.value.is_some()).ok_or_else(|| r.values.iter().find_map(|v| v.undefined_because.clone()).unwrap_or_default())?;
    let level = (s.confidence * 1000.0).round() / 10.0;
    let result = |v: &Value| {
        let limits = v.bootstrap.as_ref().map(|i| format!(", {level}% CI [{}, {}]", apa::number(i.low), apa::number(i.high))).unwrap_or_default();
        v.value.map(|x| format!("{}\u{a0}=\u{a0}{}{limits}", v.measure.symbol(), apa::number(x)))
    };
    let what = |m: Measure| match m {
        Measure::Overall => "where passages were and which code each had",
        Measure::Marking => "which stretches were marked, whatever the code,",
        Measure::Coding => "the codes, where two coders marked the same stretch,",
    };
    let compared = r.documents.iter().filter(|d| d.coders.len() > 1);
    let coders: BTreeSet<usize> = compared.clone().flat_map(|d| d.coders.iter().copied()).collect();
    let documents = |n: usize| format!("{} document{}", apa::count(n), if n == 1 { "" } else { "s" });
    let mut p = format!(
        "{} coders each marked passages in {} and gave them codes, using {} code{}. ",
        apa::capital(&apa::count(coders.len())),
        documents(r.compared),
        apa::count(r.codes.len()),
        if r.codes.len() == 1 { "" } else { "s" }
    );
    if compared.clone().any(|d| d.coders.len() < coders.len()) {
        p = p.replacen(" coders each marked passages in ", " coders marked passages in ", 1).replacen(" and gave them codes,", ", each coded by at least two of them,", 1);
    }
    p += "Agreement was measured with Krippendorff's alpha for unitizing (Krippendorff et al., 2016), which compares coders along the whole length of each document. ";
    p += &format!("Agreement on {} was {}. ", what(lead.measure), result(lead).unwrap_or_default());
    if let Some(a) = &lead.against {
        p += &apa::against(a, s.confidence);
    }
    for v in r.values.iter().filter(|v| v.measure != lead.measure) {
        if let Some(x) = result(v) {
            p += &format!("Agreement on {} was {x}. ", what(v.measure));
        }
    }
    p += &format!("Any two coders did the same on {:.1}% of the length, on average. ", r.same * 100.0);
    if r.overlaps > 0 {
        let each: Vec<String> = r.by_code.iter().filter_map(|k| Some(format!("{} for \"{}\"", apa::number(k.value?), r.codes[k.code]))).collect();
        p += "Some passages by one coder overlapped with different codes, so the codes were compared one at a time";
        p += &if each.is_empty() { ". ".into() } else { format!(", with {} of {}. ", if each.len() == 1 { "an alpha" } else { "alphas" }, listed(&each)) };
    }
    if compared.clone().any(|d| !d.length_given) {
        p += "Where a document's length was not known, it was taken to end with the last marked passage. ";
    }
    p += &if lead.bootstrap.is_some() {
        format!("Confidence intervals are percentile bootstrap intervals from {} resamples of documents. ", apa::count(s.replications))
    } else if r.compared < FEWEST_FOR_INTERVAL {
        format!("No confidence interval is given, because {} {} too few to resample. ", documents(r.compared), if r.compared == 1 { "is" } else { "are" })
    } else {
        String::new()
    };
    p += &format!("Results were computed with Prism Reliability (Version {}).", r.version);
    Ok(p)
}
