//! Every result for one set of coded data.

use prismqda_stats::correlation::{pearson, spearman, Correlation};
use prismqda_stats::dist::{norm_quantile, norm_sf};
use serde::{Deserialize, Serialize};

use crate::alpha::{alpha, alpha_by};
use crate::bootstrap;
use crate::gwet::gwet;
use crate::icc::{Icc, Model};
use crate::input::{code, Coded, Measurement, Rating, Request, Unit, FORMAT};
use crate::kappa::{kappa, Kappa, Weights};
use crate::pi::pi;
use crate::sets::{jaccard, masi};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coefficient {
    PercentAgreement,
    CohenKappa,
    KappaLinear,
    KappaQuadratic,
    ScottPi,
    FleissKappa,
    KrippendorffAlpha,
    GwetAc1,
    GwetAc2Linear,
    GwetAc2Quadratic,
    /// The intraclass correlations, named by model and by one rater's rating or the average of k.
    Icc11,
    Icc21,
    Icc31,
    Icc1k,
    Icc2k,
    Icc3k,
    /// Krippendorff's alpha for units that carry several codes, by how far two sets of codes differ.
    AlphaMasi,
    AlphaJaccard,
    /// Association between two coders, which is not agreement.
    Pearson,
    Spearman,
}

const ICCS: [(Coefficient, Model, bool); 6] = [
    (Coefficient::Icc11, Model::OneWay, false),
    (Coefficient::Icc21, Model::TwoWayRandom, false),
    (Coefficient::Icc31, Model::TwoWayMixed, false),
    (Coefficient::Icc1k, Model::OneWay, true),
    (Coefficient::Icc2k, Model::TwoWayRandom, true),
    (Coefficient::Icc3k, Model::TwoWayMixed, true),
];

impl Coefficient {
    pub fn is_icc(self) -> bool {
        ICCS.iter().any(|i| i.0 == self)
    }

    pub fn is_correlation(self) -> bool {
        matches!(self, Coefficient::Pearson | Coefficient::Spearman)
    }

    /// Whether it can stand alone in a write-up. Percent agreement ignores chance, and a correlation misses a coder who
    /// rates everything higher.
    pub fn can_lead(self) -> bool {
        self != Coefficient::PercentAgreement && !self.is_correlation()
    }

    /// Its name on screen and in tables.
    pub fn name(self) -> &'static str {
        match self {
            Coefficient::PercentAgreement => "Percent agreement",
            Coefficient::CohenKappa => "Cohen's kappa",
            Coefficient::KappaLinear => "Weighted kappa (linear)",
            Coefficient::KappaQuadratic => "Weighted kappa (quadratic)",
            Coefficient::ScottPi => "Scott's pi",
            Coefficient::FleissKappa => "Fleiss' kappa",
            Coefficient::KrippendorffAlpha => "Krippendorff's alpha",
            Coefficient::GwetAc1 => "Gwet's AC1",
            Coefficient::GwetAc2Linear => "Gwet's AC2 (linear)",
            Coefficient::GwetAc2Quadratic => "Gwet's AC2 (quadratic)",
            Coefficient::Icc11 => "ICC(1,1): one-way random, single rater",
            Coefficient::Icc21 => "ICC(2,1): two-way random, absolute agreement, single rater",
            Coefficient::Icc31 => "ICC(3,1): two-way mixed, consistency, single rater",
            Coefficient::Icc1k => "ICC(1,k): one-way random, average of raters",
            Coefficient::Icc2k => "ICC(2,k): two-way random, absolute agreement, average of raters",
            Coefficient::Icc3k => "ICC(3,k): two-way mixed, consistency, average of raters",
            Coefficient::AlphaMasi => "Krippendorff's alpha for sets (MASI)",
            Coefficient::AlphaJaccard => "Krippendorff's alpha for sets (Jaccard)",
            Coefficient::Pearson => "Pearson's correlation",
            Coefficient::Spearman => "Spearman's correlation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interval {
    pub low: f64,
    pub high: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Value {
    pub coefficient: Coefficient,
    /// `None` when the coefficient is undefined for this data; `undefined_because` says why.
    pub value: Option<f64>,
    pub undefined_because: Option<String>,
    /// Units the coefficient used, by its own rule for missing ratings.
    pub units: usize,
    /// From resampling units.
    pub bootstrap: Option<Interval>,
    /// Resamples where the coefficient was undefined, which the interval leaves out.
    pub undefined_resamples: usize,
    /// From a formula: the asymptotic standard error for Cohen's and weighted kappa, the F distribution for intraclass
    /// correlations, and Fisher's z for Pearson's correlation.
    pub formula: Option<Interval>,
    pub standard_error: Option<f64>,
    /// Whether it is above [`crate::Settings::minimum`]. `None` when no minimum was set, for percent agreement and
    /// correlations, and when the ratings leave nothing to test with, as when every one matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<Against>,
}

/// A one-sided test that a coefficient is above a minimum.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Against {
    pub minimum: f64,
    pub test: Test,
    /// The one-sided p of the z or F test. For the bootstrap, the share of resamples below the minimum.
    pub p: f64,
}

impl Against {
    /// Whether the data shows agreement above the minimum, with the error rate that goes with a confidence level.
    pub fn above(&self, confidence: f64) -> bool {
        self.p < 1.0 - confidence
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Test {
    /// From the large-sample standard error of Cohen's and weighted kappa (Fleiss, Cohen and Everitt, 1969).
    Z { z: f64 },
    /// For intraclass correlations (McGraw and Wong, 1996).
    F { f: f64, df1: f64, df2: f64 },
    /// For coefficients without a simple formula, as Hayes and Krippendorff (2007) suggest for alpha.
    Bootstrap,
}

impl Value {
    /// The interval to report: the F-based one for an intraclass correlation, where that is what readers expect, and the
    /// bootstrap one for everything else.
    pub fn interval(&self) -> Option<&Interval> {
        if self.coefficient.is_icc() { self.formula.as_ref().or(self.bootstrap.as_ref()) } else { self.bootstrap.as_ref() }
    }
}

/// How reliably one category is told from all the others.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryValue {
    /// Its place in [`Report::codes`].
    pub category: usize,
    /// How many ratings put a unit in it, among units with at least two ratings.
    pub ratings: usize,
    /// When a coder chose it, how often another coder of the same unit did too.
    pub specific_agreement: Option<f64>,
    /// Krippendorff's nominal alpha with every other category taken as one.
    pub alpha: Option<f64>,
    pub bootstrap: Option<Interval>,
}

/// Two coders compared, over the units both rated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    pub units: usize,
    pub percent_agreement: Option<f64>,
    /// Cohen's kappa for nominal data; linear and quadratic weighted kappa and Spearman's correlation for ordinal; both
    /// correlations for interval and ratio; alpha with MASI distance for sets of codes.
    pub values: Vec<PairValue>,
    /// `confusion[a][b]`: units the first coder put in category `a` and the second in `b`. Empty for interval and ratio data
    /// and for sets of codes.
    pub confusion: Vec<Vec<usize>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PairValue {
    pub coefficient: Coefficient,
    pub value: Option<f64>,
}

/// A unit whose ratings are not all the same.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Disagreement {
    /// Its place in the request.
    pub unit: usize,
    /// Each coder's category, as a place in [`Report::categories`].
    pub ratings: Vec<Option<usize>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// One category holds most of the ratings, so much agreement is expected by chance.
    SkewedCategories,
    /// Coders use the categories at different rates.
    CoderBias,
}

/// High percent agreement beside a low chance-corrected coefficient, and what lies behind it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighAgreementLowKappa {
    pub percent_agreement: f64,
    pub low: Vec<Coefficient>,
    pub largest_category: usize,
    pub largest_share: f64,
    /// The largest difference between two coders' use of the categories: 0 when they match, 1 when they share none.
    pub coder_bias: f64,
    pub causes: Vec<Cause>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub format: u32,
    /// The version of this program that computed it.
    pub version: String,
    pub measurement: Measurement,
    pub coders: Vec<String>,
    pub categories: Vec<String>,
    /// The codes in [`Report::by_category`]: the categories, except where units carry several codes.
    pub codes: Vec<String>,
    /// Units carry several codes, so each category is a set of them.
    pub several: bool,
    /// The one code this report is about, when codes are taken one at a time.
    pub code: Option<String>,
    pub units: usize,
    /// Units with at least two ratings.
    pub units_compared: usize,
    pub values: Vec<Value>,
    /// One for each code, for nominal and ordinal data.
    pub by_category: Vec<CategoryValue>,
    pub pairs: Vec<Pair>,
    pub disagreements: Vec<Disagreement>,
    pub warning: Option<HighAgreementLowKappa>,
}

impl Report {
    /// Why percent agreement is high while a corrected coefficient is low, in words.
    pub fn caution(&self) -> Option<String> {
        let w = self.warning.as_ref()?;
        let percent = |x: f64| format!("{:.1}%", x * 100.0);
        let names: Vec<&str> = w.low.iter().map(|c| c.name()).collect();
        let list = match names.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last} are", rest.join(", ")),
            _ => format!("{} is", names.concat()),
        };
        let causes: Vec<String> = w
            .causes
            .iter()
            .map(|c| match c {
                Cause::SkewedCategories => format!("\"{}\" holds {} of all ratings, so coders would often agree by chance alone.", self.categories[w.largest_category], percent(w.largest_share)),
                Cause::CoderBias => format!("Coders used the categories at different rates (a difference of up to {}), which points to different readings of the codebook.", percent(w.coder_bias)),
            })
            .collect();
        Some(format!("Percent agreement is {}, but {list} low. {}", percent(w.percent_agreement), causes.join(" ")))
    }
}

/// At this share of ratings in one category, skew is named as a cause.
const SKEWED: f64 = 0.70;
/// At this difference between two coders' category use, bias is named as a cause.
const BIASED: f64 = 0.10;

/// What a coder did with a unit, when one code is looked at alone.
const APPLIED: &str = "Applied";
const NOT_APPLIED: &str = "Not applied";

type Distance = fn(&[usize], &[usize]) -> f64;
const SET_ALPHAS: [(Coefficient, Distance); 2] = [(Coefficient::AlphaMasi, masi), (Coefficient::AlphaJaccard, jaccard)];

fn correlations_for(m: Measurement) -> &'static [Coefficient] {
    match m {
        Measurement::Nominal => &[],
        Measurement::Ordinal => &[Coefficient::Spearman],
        _ => &[Coefficient::Pearson, Coefficient::Spearman],
    }
}

fn kappas_for(m: Measurement) -> &'static [(Coefficient, Weights)] {
    match m {
        Measurement::Nominal => &[(Coefficient::CohenKappa, Weights::None)],
        Measurement::Ordinal => &[(Coefficient::KappaLinear, Weights::Linear), (Coefficient::KappaQuadratic, Weights::Quadratic)],
        _ => &[],
    }
}

/// Computes every coefficient that suits the level of measurement and the number of coders.
pub fn analyze(r: &Request) -> Result<Report, String> {
    if let Some(code) = &r.code {
        return one_code(r, code);
    }
    let data = code(r)?;
    let coders = r.coders.len();
    // Units by their ratings alone, for the coefficients that take no notice of who gave them.
    let given: Vec<Vec<usize>> = data.units.iter().map(|u| u.iter().flatten().copied().collect()).collect();
    let units_compared = given.iter().filter(|u| u.len() >= 2).count();

    let mut values = Vec::new();
    let shares: Vec<Option<f64>> = given.iter().map(|u| matching(u)).collect();
    values.push(resampled(r, Coefficient::PercentAgreement, units_compared, |pick| mean(pick.iter().filter_map(|&i| shares[i]))));
    if coders == 2 {
        for &(c, w) in kappas_for(r.measurement).iter().filter(|_| data.sets.is_none()) {
            values.push(two_coder_kappa(r, &data, c, w));
        }
    }
    if r.measurement == Measurement::Nominal && data.sets.is_none() {
        // Fleiss' kappa uses the units every coder rated.
        let (c, ratings, least) = if coders == 2 { (Coefficient::ScottPi, 1, 1) } else { (Coefficient::FleissKappa, coders, 2) };
        let units = given.iter().filter(|u| u.len() >= ratings.max(2)).count();
        values.push(resampled(r, c, units, |pick| pi(pick.iter().map(|&i| &given[i][..]).filter(|u| u.len() >= ratings), data.labels.len(), least)));
    }
    if let Some((_, members)) = &data.sets {
        for (c, distance) in SET_ALPHAS {
            let k = members.len();
            let between: Vec<f64> = members.iter().flat_map(|a| members.iter().map(move |b| distance(a, b))).collect();
            values.push(resampled(r, c, units_compared, |pick| {
                let picked: Vec<&[usize]> = pick.iter().map(|&i| given[i].as_slice()).collect();
                alpha_by(&picked, k, |a, b| between[a * k + b])
            }));
        }
    } else {
        values.push(resampled(r, Coefficient::KrippendorffAlpha, units_compared, |pick| {
            let picked: Vec<&[usize]> = pick.iter().map(|&i| given[i].as_slice()).collect();
            alpha(&picked, &data.values, r.measurement)
        }));
    }
    let categorical = matches!(r.measurement, Measurement::Nominal | Measurement::Ordinal);
    let gwets: &[(Coefficient, Weights)] = match r.measurement {
        Measurement::Nominal if data.sets.is_none() => &[(Coefficient::GwetAc1, Weights::None)],
        Measurement::Ordinal => &[(Coefficient::GwetAc2Linear, Weights::Linear), (Coefficient::GwetAc2Quadratic, Weights::Quadratic)],
        _ => &[],
    };
    for &(c, w) in gwets {
        values.push(resampled(r, c, units_compared, |pick| {
            let picked: Vec<&[usize]> = pick.iter().map(|&i| given[i].as_slice()).collect();
            gwet(&picked, data.labels.len(), w)
        }));
    }
    if !categorical {
        values.extend(intraclass(r, &data));
    }
    if coders == 2 {
        values.extend(correlations_for(r.measurement).iter().map(|&c| two_coder_correlation(r, &data, c)));
    }
    let by_category = if categorical { each_category(r, &data, &given) } else { Vec::new() };

    let disagreements = given
        .iter()
        .enumerate()
        .filter(|(_, u)| u.windows(2).any(|w| w[0] != w[1]))
        .map(|(i, _)| Disagreement { unit: i, ratings: data.units[i].clone() })
        .collect();
    let warning = warn(r, &data, &values);
    Ok(Report {
        format: FORMAT,
        version: env!("CARGO_PKG_VERSION").into(),
        measurement: r.measurement,
        coders: r.coders.clone(),
        pairs: (0..coders).flat_map(|a| (a + 1..coders).map(move |b| (a, b))).map(|(a, b)| pair(r.measurement, &data, a, b)).collect(),
        by_category,
        several: data.sets.is_some(),
        code: None,
        codes: data.sets.map_or_else(|| data.labels.clone(), |s| s.0),
        categories: data.labels,
        units: r.units.len(),
        units_compared,
        values,
        disagreements,
        warning,
    })
}

/// Whether each coder gave each unit one code, whatever else they gave it. The table of all the codes stays, so a weak
/// one can be found.
fn one_code(r: &Request, code: &str) -> Result<Report, String> {
    if r.measurement != Measurement::Nominal {
        return Err("Codes are taken one at a time at the nominal level.".into());
    }
    let all = Request { code: None, ..r.clone() };
    let data = crate::input::code(&all)?;
    let codes = data.sets.as_ref().map_or(&data.labels, |s| &s.0);
    if !codes.iter().any(|c| c == code) {
        return Err(format!("No coder used the code \"{code}\"."));
    }
    let applied = |x: &Rating| Rating::Label(if x.codes().iter().any(|c| c == code) { APPLIED } else { NOT_APPLIED }.into());
    let units = r.units.iter().map(|u| Unit { ratings: u.ratings.iter().map(|x| x.as_ref().map(applied)).collect(), ..u.clone() }).collect();
    let report = analyze(&Request { units, categories: Some(vec![APPLIED.into(), NOT_APPLIED.into()]), ..all })?;
    let given: Vec<Vec<usize>> = data.units.iter().map(|u| u.iter().flatten().copied().collect()).collect();
    Ok(Report { by_category: each_category(r, &data, &given), codes: codes.clone(), code: Some(code.into()), ..report })
}

/// The share of pairs of ratings in a unit that match.
fn matching(u: &[usize]) -> Option<f64> {
    let pairs = u.len() * u.len().saturating_sub(1) / 2;
    let same: usize = (0..u.len()).map(|i| u[..i].iter().filter(|b| **b == u[i]).count()).sum();
    (pairs > 0).then(|| same as f64 / pairs as f64)
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f64> {
    let (sum, n) = values.fold((0.0, 0usize), |(s, n), v| (s + v, n + 1));
    (n > 0).then(|| sum / n as f64)
}

fn finish(coefficient: Coefficient, value: Option<f64>, units: usize) -> Value {
    let why = if units == 0 { "No unit has the ratings this coefficient needs." } else { "The ratings do not vary enough: agreement above chance cannot be measured when everyone uses one category." };
    Value { coefficient, value, undefined_because: value.is_none().then(|| why.into()), units, bootstrap: None, undefined_resamples: 0, formula: None, standard_error: None, against: None }
}

fn resampled(r: &Request, coefficient: Coefficient, units: usize, mut compute: impl FnMut(&[usize]) -> Option<f64>) -> Value {
    let all: Vec<usize> = (0..r.units.len()).collect();
    let mut v = finish(coefficient, compute(&all), units);
    let s = &r.settings;
    if v.value.is_some() {
        if let Some(p) = bootstrap::percentile(all.len(), s.replications, s.seed, s.confidence, compute) {
            v.bootstrap = Some(Interval { low: p.low, high: p.high });
            v.undefined_resamples = p.undefined;
            if let Some(minimum) = s.minimum.filter(|_| coefficient.can_lead()) {
                v.against = p.below(minimum).map(|p| Against { minimum, test: Test::Bootstrap, p });
            }
        }
    }
    v
}

/// The table of counts for two coders, over the units both rated.
fn table(data: &Coded, a: usize, b: usize, pick: impl Iterator<Item = usize>) -> Vec<Vec<f64>> {
    let k = data.labels.len();
    let mut t = vec![vec![0.0; k]; k];
    for i in pick {
        if let (Some(x), Some(y)) = (data.units[i][a], data.units[i][b]) {
            t[x][y] += 1.0;
        }
    }
    t
}

fn two_coder_kappa(r: &Request, data: &Coded, coefficient: Coefficient, weights: Weights) -> Value {
    let compute = |pick: &[usize]| kappa(&table(data, 0, 1, pick.iter().copied()), weights);
    let both = data.units.iter().filter(|u| u.iter().all(Option::is_some)).count();
    let mut v = resampled(r, coefficient, both, |pick| compute(pick).map(|k| k.value));
    let all: Vec<usize> = (0..data.units.len()).collect();
    if let Some(Kappa { value, standard_error }) = compute(&all) {
        let reach = norm_quantile(0.5 + r.settings.confidence / 2.0) * standard_error;
        v.standard_error = Some(standard_error);
        v.formula = Some(Interval { low: (value - reach).max(-1.0), high: (value + reach).min(1.0) });
        v.against = r.settings.minimum.filter(|_| standard_error > 1e-9).map(|minimum| {
            let z = (value - minimum) / standard_error;
            Against { minimum, test: Test::Z { z }, p: norm_sf(z) }
        });
    }
    v
}

fn correlation(c: Coefficient, both: &[(usize, usize)], values: &[f64], confidence: f64) -> Option<Correlation> {
    let (x, y): (Vec<f64>, Vec<f64>) = both.iter().map(|&(a, b)| (values[a], values[b])).unzip();
    if c == Coefficient::Pearson { pearson(&x, &y, confidence) } else { spearman(&x, &y, confidence) }
}

/// Over the units both coders rated.
fn two_coder_correlation(r: &Request, data: &Coded, c: Coefficient) -> Value {
    let pairs: Vec<Option<(usize, usize)>> = data.units.iter().map(|u| Some((u[0]?, u[1]?))).collect();
    let compute = |pick: &[usize]| correlation(c, &pick.iter().filter_map(|&i| pairs[i]).collect::<Vec<_>>(), &data.values, r.settings.confidence);
    let both = pairs.iter().flatten().count();
    let mut v = resampled(r, c, both, |pick| compute(pick).map(|k| k.r));
    let all: Vec<usize> = (0..pairs.len()).collect();
    v.formula = compute(&all).and_then(|k| k.ci).map(|(low, high)| Interval { low, high });
    if v.value.is_none() && both > 0 {
        v.undefined_because = Some("A correlation needs at least three units that both coders rated, with ratings that vary.".into());
    }
    v
}

/// The six intraclass correlations, over the units every coder rated.
fn intraclass(r: &Request, data: &Coded) -> Vec<Value> {
    let rows: Vec<Option<Vec<f64>>> = data.units.iter().map(|u| u.iter().map(|c| c.map(|c| data.values[c])).collect()).collect();
    let table = |pick: &[usize]| Icc::new(&pick.iter().filter_map(|&i| rows[i].as_deref()).collect::<Vec<_>>());
    let complete = rows.iter().flatten().count();
    let all = table(&(0..rows.len()).collect::<Vec<_>>());
    ICCS.iter()
        .map(|&(c, model, average)| {
            let mut v = resampled(r, c, complete, |pick| table(pick)?.value(model, average));
            v.formula = all.as_ref().and_then(|t| t.interval(model, average, r.settings.confidence)).map(|(low, high)| Interval { low, high });
            v.against = r.settings.minimum.and_then(|minimum| {
                let (f, (df1, df2), p) = all.as_ref()?.above(model, average, minimum)?;
                Some(Against { minimum, test: Test::F { f, df1, df2 }, p })
            });
            if v.value.is_none() && complete > 0 {
                v.undefined_because = Some("An intraclass correlation needs at least two units that every coder rated, with averages that differ.".into());
            }
            v
        })
        .collect()
}

fn each_category(r: &Request, data: &Coded, given: &[Vec<usize>]) -> Vec<CategoryValue> {
    match &data.sets {
        Some((codes, members)) => (0..codes.len()).map(|c| one_category(r, given, c, |rating| members[rating].contains(&c))).collect(),
        None => (0..data.labels.len()).map(|c| one_category(r, given, c, |rating| rating == c)).collect(),
    }
}

/// `holds` says whether a rating is, or includes, the category.
fn one_category(r: &Request, given: &[Vec<usize>], category: usize, holds: impl Fn(usize) -> bool) -> CategoryValue {
    // For each unit with two or more ratings: how many it has, how many are this category, and the pairs of one of each,
    // weighted as alpha weights them.
    let units: Vec<Option<(f64, f64, f64)>> = given
        .iter()
        .map(|u| {
            let (m, here) = (u.len() as f64, u.iter().filter(|c| holds(**c)).count() as f64);
            (u.len() >= 2).then(|| (m, here, here * (m - here) / (m - 1.0)))
        })
        .collect();
    let sums = |pick: &mut dyn Iterator<Item = usize>| pick.filter_map(|i| units[i]).fold((0.0, 0.0, 0.0), |s, u| (s.0 + u.0, s.1 + u.1, s.2 + u.2));
    let alpha = |(n, here, mixed): (f64, f64, f64)| (here > 0.0 && here < n).then(|| 1.0 - (n - 1.0) * mixed / (here * (n - here)));
    let all = sums(&mut (0..units.len()));
    let s = &r.settings;
    let value = alpha(all);
    let interval = value.and_then(|_| bootstrap::percentile(units.len(), s.replications, s.seed, s.confidence, |pick| alpha(sums(&mut pick.iter().copied()))));
    CategoryValue {
        category,
        ratings: all.1 as usize,
        specific_agreement: (all.1 > 0.0).then(|| 1.0 - all.2 / all.1),
        alpha: value,
        bootstrap: interval.map(|p| Interval { low: p.low, high: p.high }),
    }
}

fn pair(m: Measurement, data: &Coded, a: usize, b: usize) -> Pair {
    let both: Vec<(usize, usize)> = data.units.iter().filter_map(|u| Some((u[a]?, u[b]?))).collect();
    let categorical = data.sets.is_none() && matches!(m, Measurement::Nominal | Measurement::Ordinal);
    let t = if categorical { table(data, a, b, 0..data.units.len()) } else { Vec::new() };
    let values = if let Some((_, members)) = &data.sets {
        let units: Vec<[usize; 2]> = both.iter().map(|(x, y)| [*x, *y]).collect();
        let (coefficient, distance) = SET_ALPHAS[0];
        vec![PairValue { coefficient, value: alpha_by(&units.iter().map(|u| &u[..]).collect::<Vec<_>>(), members.len(), |a, b| distance(&members[a], &members[b])) }]
    } else {
        let correlate = |&coefficient: &Coefficient| PairValue { coefficient, value: correlation(coefficient, &both, &data.values, 0.95).map(|c| c.r) };
        kappas_for(m).iter().map(|&(coefficient, w)| PairValue { coefficient, value: kappa(&t, w).map(|k| k.value) }).chain(correlations_for(m).iter().map(correlate)).collect()
    };
    Pair {
        first: a,
        second: b,
        units: both.len(),
        percent_agreement: mean(both.iter().map(|(x, y)| f64::from(u8::from(x == y)))),
        values,
        confusion: t.iter().map(|row| row.iter().map(|c| *c as usize).collect()).collect(),
    }
}

fn warn(r: &Request, data: &Coded, values: &[Value]) -> Option<HighAgreementLowKappa> {
    if data.sets.is_some() || !matches!(r.measurement, Measurement::Nominal | Measurement::Ordinal) {
        return None;
    }
    let percent_agreement = values.first()?.value.filter(|p| *p >= r.settings.high_agreement)?;
    let low: Vec<Coefficient> = values[1..].iter().filter(|v| v.coefficient.can_lead() && v.value.is_some_and(|x| x < r.settings.low_coefficient)).map(|v| v.coefficient).collect();
    if low.is_empty() {
        return None;
    }
    // Each coder's share of each category, and the pooled shares.
    let k = data.labels.len();
    let shares = |coders: std::ops::Range<usize>| -> Vec<f64> {
        let mut n = vec![0.0; k];
        data.units.iter().flat_map(|u| u[coders.clone()].iter().flatten()).for_each(|c| n[*c] += 1.0);
        let total: f64 = n.iter().sum();
        n.iter().map(|x| x / total.max(1.0)).collect()
    };
    let coders = r.coders.len();
    let by_coder: Vec<Vec<f64>> = (0..coders).map(|c| shares(c..c + 1)).filter(|s| s.iter().sum::<f64>() > 0.0).collect();
    let mut coder_bias = 0.0f64;
    for (i, a) in by_coder.iter().enumerate() {
        for b in &by_coder[..i] {
            coder_bias = coder_bias.max(a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum::<f64>() / 2.0);
        }
    }
    let pooled = shares(0..coders);
    let largest_category = (0..k).max_by(|a, b| pooled[*a].total_cmp(&pooled[*b]))?;
    let largest_share = pooled[largest_category];
    let mut causes = Vec::new();
    if largest_share >= SKEWED || coder_bias < BIASED {
        causes.push(Cause::SkewedCategories);
    }
    if coder_bias >= BIASED {
        causes.push(Cause::CoderBias);
    }
    Some(HighAgreementLowKappa { percent_agreement, low, largest_category, largest_share, coder_bias, causes })
}
