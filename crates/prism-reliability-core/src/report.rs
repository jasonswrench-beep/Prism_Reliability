//! Every result for one set of coded data.

use prismqda_stats::{self as shared, dist::norm_quantile};
use serde::{Deserialize, Serialize};

use crate::alpha::alpha;
use crate::bootstrap;
use crate::gwet::gwet;
use crate::icc::{Icc, Model};
use crate::input::{code, Coded, Measurement, Request, FORMAT};
use crate::kappa::{kappa, Kappa, Weights};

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
    /// correlations.
    pub formula: Option<Interval>,
    pub standard_error: Option<f64>,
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
    /// Its place in [`Report::categories`].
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
    /// Cohen's kappa for nominal data; linear and quadratic weighted kappa for ordinal.
    pub kappas: Vec<PairValue>,
    /// `confusion[a][b]`: units the first coder put in category `a` and the second in `b`. Empty for interval and ratio data.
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
    pub units: usize,
    /// Units with at least two ratings.
    pub units_compared: usize,
    pub values: Vec<Value>,
    /// One for each category, for nominal and ordinal data.
    pub by_category: Vec<CategoryValue>,
    pub pairs: Vec<Pair>,
    pub disagreements: Vec<Disagreement>,
    pub warning: Option<HighAgreementLowKappa>,
}

/// At this share of ratings in one category, skew is named as a cause.
const SKEWED: f64 = 0.70;
/// At this difference between two coders' category use, bias is named as a cause.
const BIASED: f64 = 0.10;

fn kappas_for(m: Measurement) -> &'static [(Coefficient, Weights)] {
    match m {
        Measurement::Nominal => &[(Coefficient::CohenKappa, Weights::None)],
        Measurement::Ordinal => &[(Coefficient::KappaLinear, Weights::Linear), (Coefficient::KappaQuadratic, Weights::Quadratic)],
        _ => &[],
    }
}

/// Computes every coefficient that suits the level of measurement and the number of coders.
pub fn analyze(r: &Request) -> Result<Report, String> {
    let data = code(r)?;
    let coders = r.coders.len();
    // Units by their ratings alone, for the coefficients that take no notice of who gave them.
    let given: Vec<Vec<usize>> = data.units.iter().map(|u| u.iter().flatten().copied().collect()).collect();
    let units_compared = given.iter().filter(|u| u.len() >= 2).count();

    let mut values = Vec::new();
    let shares: Vec<Option<f64>> = given.iter().map(|u| matching(u)).collect();
    values.push(resampled(r, Coefficient::PercentAgreement, units_compared, |pick| mean(pick.iter().filter_map(|&i| shares[i]))));
    if coders == 2 {
        for &(c, w) in kappas_for(r.measurement) {
            values.push(two_coder_kappa(r, &data, c, w));
        }
    }
    if r.measurement == Measurement::Nominal {
        let table = shared::Ratings::new(data.labels.len().max(2), data.units.clone())?;
        let (which, ours) = if coders == 2 { (shared::Coefficient::ScottPi, Coefficient::ScottPi) } else { (shared::Coefficient::FleissKappa, Coefficient::FleissKappa) };
        values.push(nominal(r, &table, which, ours));
    }
    values.push(resampled(r, Coefficient::KrippendorffAlpha, units_compared, |pick| {
        let picked: Vec<&[usize]> = pick.iter().map(|&i| given[i].as_slice()).collect();
        alpha(&picked, &data.values, r.measurement)
    }));
    let categorical = matches!(r.measurement, Measurement::Nominal | Measurement::Ordinal);
    let gwets: &[(Coefficient, Weights)] = match r.measurement {
        Measurement::Nominal => &[(Coefficient::GwetAc1, Weights::None)],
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
    let by_category = if categorical { (0..data.labels.len()).map(|c| one_category(r, &given, c)).collect() } else { Vec::new() };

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
        categories: data.labels,
        units: r.units.len(),
        units_compared,
        values,
        disagreements,
        warning,
    })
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
    Value { coefficient, value, undefined_because: value.is_none().then(|| why.into()), units, bootstrap: None, undefined_resamples: 0, formula: None, standard_error: None }
}

fn resampled(r: &Request, coefficient: Coefficient, units: usize, mut compute: impl FnMut(&[usize]) -> Option<f64>) -> Value {
    let all: Vec<usize> = (0..r.units.len()).collect();
    let mut v = finish(coefficient, compute(&all), units);
    let s = &r.settings;
    if v.value.is_some() {
        if let Some(p) = bootstrap::percentile(all.len(), s.replications, s.seed, s.confidence, compute) {
            v.bootstrap = Some(Interval { low: p.low, high: p.high });
            v.undefined_resamples = p.undefined;
        }
    }
    v
}

fn nominal(r: &Request, table: &shared::Ratings, which: shared::Coefficient, ours: Coefficient) -> Value {
    let a = shared::agreement(table);
    let units = if which == shared::Coefficient::FleissKappa { a.fleiss_units } else { a.units_compared };
    let mut v = finish(ours, a.get(which), units);
    let s = &r.settings;
    if v.value.is_some() {
        if let Some(i) = shared::bootstrap_interval(table, which, s.replications, s.seed, s.confidence) {
            v.bootstrap = Some(Interval { low: i.low, high: i.high });
            v.undefined_resamples = i.undefined;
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
            if v.value.is_none() && complete > 0 {
                v.undefined_because = Some("An intraclass correlation needs at least two units that every coder rated, with averages that differ.".into());
            }
            v
        })
        .collect()
}

fn one_category(r: &Request, given: &[Vec<usize>], category: usize) -> CategoryValue {
    // For each unit with two or more ratings: how many it has, how many are this category, and the pairs of one of each,
    // weighted as alpha weights them.
    let units: Vec<Option<(f64, f64, f64)>> = given
        .iter()
        .map(|u| {
            let (m, here) = (u.len() as f64, u.iter().filter(|c| **c == category).count() as f64);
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
    let categorical = matches!(m, Measurement::Nominal | Measurement::Ordinal);
    let t = if categorical { table(data, a, b, 0..data.units.len()) } else { Vec::new() };
    Pair {
        first: a,
        second: b,
        units: both.len(),
        percent_agreement: mean(both.iter().map(|(x, y)| f64::from(u8::from(x == y)))),
        kappas: kappas_for(m).iter().map(|&(coefficient, w)| PairValue { coefficient, value: kappa(&t, w).map(|k| k.value) }).collect(),
        confusion: t.iter().map(|row| row.iter().map(|c| *c as usize).collect()).collect(),
    }
}

fn warn(r: &Request, data: &Coded, values: &[Value]) -> Option<HighAgreementLowKappa> {
    if !matches!(r.measurement, Measurement::Nominal | Measurement::Ordinal) {
        return None;
    }
    let percent_agreement = values.first()?.value.filter(|p| *p >= r.settings.high_agreement)?;
    let low: Vec<Coefficient> = values[1..].iter().filter(|v| v.value.is_some_and(|x| x < r.settings.low_coefficient)).map(|v| v.coefficient).collect();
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
