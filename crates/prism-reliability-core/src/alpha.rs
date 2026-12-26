//! Krippendorff's alpha at every level of measurement, for any number of coders, with missing ratings.
//!
//! Written from Krippendorff's definition (alpha = 1 - observed / expected disagreement over pairable values).
//! The ordinal difference between two categories is the distance between their midranks among the pairable values, so
//! ordinal alpha is interval alpha computed on midranks. Squared differences are summed as deviations from a mean, which
//! costs one pass over the ratings instead of one over every pair of categories.

use crate::Measurement;

/// `units` holds each unit's ratings as positions in `values` (ascending; for nominal data only the positions matter).
/// Units with fewer than two ratings contribute nothing. `None` when alpha is undefined.
pub fn alpha(units: &[&[usize]], values: &[f64], measurement: Measurement) -> Option<f64> {
    let pairable = || units.iter().filter(|u| u.len() >= 2);
    let mut count = vec![0.0; values.len()];
    for &c in pairable().flat_map(|u| u.iter()) {
        count[c] += 1.0;
    }
    let n: f64 = count.iter().sum();
    if count.iter().filter(|c| **c > 0.0).count() < 2 {
        return None;
    }
    let (observed, expected) = match measurement {
        Measurement::Interval => squared(pairable(), &count, values, n),
        Measurement::Ordinal => {
            let mut before = 0.0;
            let midranks: Vec<f64> = count
                .iter()
                .map(|c| {
                    let rank = before + c / 2.0;
                    before += c;
                    rank
                })
                .collect();
            squared(pairable(), &count, &midranks, n)
        }
        Measurement::Nominal => by_pairs(pairable(), &count, |a, b| f64::from(u8::from(a != b))),
        Measurement::Ratio => by_pairs(pairable(), &count, |a, b| if a == b { 0.0 } else { ((values[a] - values[b]) / (values[a] + values[b])).powi(2) }),
    };
    let a = 1.0 - (n - 1.0) * observed / expected;
    a.is_finite().then_some(a)
}

/// Alpha with any difference between two of `categories` categories: 0 for the same, up to 1 for nothing in common.
pub fn alpha_by(units: &[&[usize]], categories: usize, difference: impl Fn(usize, usize) -> f64) -> Option<f64> {
    let pairable = || units.iter().filter(|u| u.len() >= 2);
    let mut count = vec![0.0; categories];
    pairable().flat_map(|u| u.iter()).for_each(|&c| count[c] += 1.0);
    let (observed, expected) = by_pairs(pairable(), &count, difference);
    let a = 1.0 - (count.iter().sum::<f64>() - 1.0) * observed / expected;
    a.is_finite().then_some(a)
}

/// Observed and expected sums of squared differences between scores, over ordered pairs.
fn squared<'a>(units: impl Iterator<Item = &'a &'a [usize]>, count: &[f64], score: &[f64], n: f64) -> (f64, f64) {
    let mut observed = 0.0;
    for u in units {
        let m = u.len() as f64;
        let mean = u.iter().map(|&c| score[c]).sum::<f64>() / m;
        observed += 2.0 * m * u.iter().map(|&c| (score[c] - mean).powi(2)).sum::<f64>() / (m - 1.0);
    }
    let mean = count.iter().zip(score).map(|(c, s)| c * s).sum::<f64>() / n;
    (observed, 2.0 * n * count.iter().zip(score).map(|(c, s)| c * (s - mean).powi(2)).sum::<f64>())
}

fn by_pairs<'a>(units: impl Iterator<Item = &'a &'a [usize]>, count: &[f64], difference: impl Fn(usize, usize) -> f64) -> (f64, f64) {
    let mut observed = 0.0;
    for u in units {
        let mut sum = 0.0;
        for (i, &a) in u.iter().enumerate() {
            for &b in &u[..i] {
                sum += 2.0 * difference(a, b);
            }
        }
        observed += sum / (u.len() as f64 - 1.0);
    }
    let used: Vec<usize> = (0..count.len()).filter(|&c| count[c] > 0.0).collect();
    let mut expected = 0.0;
    for (i, &a) in used.iter().enumerate() {
        for &b in &used[..i] {
            expected += 2.0 * count[a] * count[b] * difference(a, b);
        }
    }
    (observed, expected)
}
