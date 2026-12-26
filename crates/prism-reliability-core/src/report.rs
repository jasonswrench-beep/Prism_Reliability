//! Every result for one set of coded data.

use prismqda_stats::{self as shared, dist::norm_quantile};
use serde::{Deserialize, Serialize};

use crate::alpha::alpha;
use crate::bootstrap;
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
    /// From the asymptotic standard error, for Cohen's and weighted kappa.
    pub asymptotic: Option<Interval>,
    pub standard_error: Option<f64>,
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
    Value { coefficient, value, undefined_because: value.is_none().then(|| why.into()), units, bootstrap: None, undefined_resamples: 0, asymptotic: None, standard_error: None }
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
        v.asymptotic = Some(Interval { low: (value - reach).max(-1.0), high: (value + reach).min(1.0) });
    }
    v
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
