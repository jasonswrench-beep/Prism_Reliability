//! What a reliability analysis is given, and how ratings become positions on a scale.

use serde::{Deserialize, Serialize};

/// The version of [`Request`] and [`crate::Report`] as JSON. Raised when a change would break a program that reads them.
pub const FORMAT: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measurement {
    Nominal,
    Ordinal,
    Interval,
    Ratio,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Rating {
    Number(f64),
    Label(String),
    /// Several codes on one unit, in any order. Empty when the coder looked at the unit and gave it none.
    Set(Vec<String>),
}

impl Rating {
    /// The rating as the name of a category.
    pub fn label(&self) -> String {
        match self {
            // Adding zero turns -0 into 0, so the two are one category.
            Rating::Number(x) => format!("{}", x + 0.0),
            Rating::Label(s) => s.clone(),
            Rating::Set(_) => match self.codes() {
                codes if codes.is_empty() => "No code".into(),
                codes => codes.join("; "),
            },
        }
    }

    /// Each code once, in alphabetical order. A single rating is one code.
    pub fn codes(&self) -> Vec<String> {
        match self {
            Rating::Set(codes) => {
                let mut codes = codes.clone();
                codes.sort();
                codes.dedup();
                codes
            }
            one => vec![one.label()],
        }
    }

    fn number(&self) -> Option<f64> {
        match self {
            Rating::Number(x) => Some(x + 0.0),
            Rating::Label(s) => s.trim().parse::<f64>().ok().map(|x| x + 0.0),
            Rating::Set(_) => None,
        }
        .filter(|x| x.is_finite())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    pub id: String,
    /// The words of the unit, for the disagreement list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// One per coder, in the order of [`Request::coders`]. `None` (null) where a coder did not rate the unit.
    pub ratings: Vec<Option<Rating>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub confidence: f64,
    pub replications: usize,
    pub seed: u64,
    /// The warning about high agreement beside a low coefficient appears when percent agreement is at least this...
    pub high_agreement: f64,
    /// ...and a chance-corrected coefficient is below this.
    pub low_coefficient: f64,
    /// Test whether agreement is above this value, between 0 and 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<f64>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { confidence: 0.95, replications: 10_000, seed: 20_261_226, high_agreement: 0.80, low_coefficient: 0.60, minimum: None }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    /// [`FORMAT`].
    pub format: u32,
    /// The program that sent the data, when it was not Prism Reliability itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_by: Option<String>,
    pub measurement: Measurement,
    pub coders: Vec<String>,
    /// The coders who are AI models, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<String>,
    /// Every category of the scheme, in order for an ordinal scale. Needed for ordinal data in words; otherwise the
    /// categories found in the ratings are used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub categories: Option<Vec<String>>,
    /// Compare only whether each coder gave a unit this one code. For units that carry several codes, taken one at a time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    pub units: Vec<Unit>,
    #[serde(default)]
    pub settings: Settings,
}

/// The different codes in the data: numbers in order, then words alphabetically.
pub fn categories(r: &Request) -> Vec<String> {
    let mut found: Vec<(f64, String)> = given(r).flat_map(|(_, x)| x.codes()).map(|c| (Rating::Label(c.clone()).number().unwrap_or(f64::INFINITY), c)).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    found.dedup_by(|a, b| a.1 == b.1);
    found.into_iter().map(|f| f.1).collect()
}

/// Ratings as positions in `labels`.
#[derive(Debug)]
pub(crate) struct Coded {
    pub labels: Vec<String>,
    /// The number each category stands for. Its position, for nominal and ordinal data.
    pub values: Vec<f64>,
    pub units: Vec<Vec<Option<usize>>>,
    /// Where units carry several codes: the codes, and which of them each category (a set of codes) holds.
    pub sets: Option<(Vec<String>, Vec<Vec<usize>>)>,
}

pub(crate) fn code(r: &Request) -> Result<Coded, String> {
    if r.format != FORMAT {
        return Err(format!("This data is in format {}, and this version reads format {FORMAT}.", r.format));
    }
    if r.coders.len() < 2 {
        return Err("Agreement needs at least two coders.".into());
    }
    if r.units.is_empty() {
        return Err("There are no units to compare.".into());
    }
    let s = &r.settings;
    if !(s.confidence > 0.0 && s.confidence < 1.0) {
        return Err("The confidence level must be between 0 and 1.".into());
    }
    if s.minimum.is_some_and(|m| !(m > 0.0 && m < 1.0)) {
        return Err("The minimum to test against must be above 0 and below 1.".into());
    }
    if let Some(u) = r.units.iter().find(|u| u.ratings.len() != r.coders.len()) {
        return Err(format!("Unit {} has {} ratings, but there are {} coders.", u.id, u.ratings.len(), r.coders.len()));
    }
    if let Some((u, _)) = given(r).find(|(_, x)| matches!(x, Rating::Number(n) if !n.is_finite())) {
        return Err(format!("Unit {} has a rating that is not a finite number.", u.id));
    }
    match r.measurement {
        Measurement::Nominal if has_sets(r) => sets(r),
        _ if has_sets(r) => Err("Units that carry several codes are compared at the nominal level.".into()),
        Measurement::Interval | Measurement::Ratio => numbers(r),
        Measurement::Nominal | Measurement::Ordinal => scale(r),
    }
}

fn given(r: &Request) -> impl Iterator<Item = (&Unit, &Rating)> {
    r.units.iter().flat_map(|u| u.ratings.iter().flatten().map(move |x| (u, x)))
}

/// Whether units can carry several codes.
pub fn has_sets(r: &Request) -> bool {
    given(r).any(|(_, x)| matches!(x, Rating::Set(_)))
}

/// Each different set of codes is a category.
fn sets(r: &Request) -> Result<Coded, String> {
    let codes = r.categories.clone().unwrap_or_else(|| categories(r));
    let mut labels: Vec<(String, Vec<String>)> = given(r).map(|(_, x)| (x.label(), x.codes())).collect();
    labels.sort();
    labels.dedup();
    let place = |c: &String| codes.iter().position(|k| k == c).ok_or_else(|| format!("The code \"{c}\" is used in the data but is not in the list of codes."));
    let members = labels.iter().map(|(_, m)| m.iter().map(place).collect()).collect::<Result<_, String>>()?;
    let at = |x: &Rating| labels.binary_search(&(x.label(), x.codes())).ok();
    let units = r.units.iter().map(|u| u.ratings.iter().map(|x| x.as_ref().and_then(at)).collect()).collect();
    let labels: Vec<String> = labels.into_iter().map(|l| l.0).collect();
    Ok(Coded { values: (0..labels.len()).map(|i| i as f64).collect(), labels, units, sets: Some((codes, members)) })
}

fn numbers(r: &Request) -> Result<Coded, String> {
    let mut values = Vec::new();
    for (u, x) in given(r) {
        let v = x.number().ok_or_else(|| format!("Unit {} has the rating \"{}\", which is not a number.", u.id, x.label()))?;
        if r.measurement == Measurement::Ratio && v < 0.0 {
            return Err(format!("Unit {} has the rating {v}. Ratio data cannot be negative; use interval instead.", u.id));
        }
        values.push(v);
    }
    values.sort_by(f64::total_cmp);
    values.dedup();
    let at = |x: &Rating| values.iter().position(|v| Some(*v) == x.number());
    let units = r.units.iter().map(|u| u.ratings.iter().map(|x| x.as_ref().and_then(at)).collect()).collect();
    Ok(Coded { labels: values.iter().map(|v| format!("{v}")).collect(), units, values, sets: None })
}

fn scale(r: &Request) -> Result<Coded, String> {
    let labels = match &r.categories {
        Some(list) => {
            if let Some((i, l)) = list.iter().enumerate().find(|(i, l)| list[..*i].contains(l)) {
                return Err(format!("The category \"{l}\" is listed twice (the second time at place {}).", i + 1));
            }
            list.clone()
        }
        None => {
            let mut found: Vec<(Option<f64>, String)> = given(r).map(|(_, x)| (x.number(), x.label())).collect();
            let numeric = found.iter().all(|f| f.0.is_some());
            if r.measurement == Measurement::Ordinal && !numeric {
                return Err("List the categories from lowest to highest: an ordinal scale in words has no order of its own.".into());
            }
            found.sort_by(|a, b| if numeric { a.0.partial_cmp(&b.0).expect("finite").then_with(|| a.1.cmp(&b.1)) } else { a.1.cmp(&b.1) });
            found.dedup_by(|a, b| a.1 == b.1);
            if let Some(w) = found.windows(2).find(|w| r.measurement == Measurement::Ordinal && w[0].0 == w[1].0) {
                return Err(format!("\"{}\" and \"{}\" are the same number written two ways.", w[0].1, w[1].1));
            }
            found.into_iter().map(|f| f.1).collect()
        }
    };
    let mut units = Vec::with_capacity(r.units.len());
    for u in &r.units {
        let mut row = Vec::with_capacity(u.ratings.len());
        for x in &u.ratings {
            row.push(match x {
                None => None,
                Some(x) => {
                    let l = x.label();
                    Some(labels.iter().position(|k| *k == l).ok_or_else(|| format!("Unit {} has the rating \"{l}\", which is not one of the categories.", u.id))?)
                }
            });
        }
        units.push(row);
    }
    Ok(Coded { values: (0..labels.len()).map(|i| i as f64).collect(), labels, units, sets: None })
}
