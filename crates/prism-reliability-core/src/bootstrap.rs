//! Percentile bootstrap intervals, resampling units with replacement.
//!
//! The draws and the percentile rule are those of `prismqda_stats::agreement::bootstrap_intervals`, so with one seed every
//! coefficient of a report is computed on the same resamples, whichever crate computes it.

use prismqda_stats::SplitMix64;

#[derive(Debug, Clone, PartialEq)]
pub struct Percentile {
    pub low: f64,
    pub high: f64,
    /// Resamples where the coefficient was undefined, which are left out.
    pub undefined: usize,
}

/// `value` gives the coefficient for the units picked (by index, with repeats).
pub fn percentile(units: usize, replications: usize, seed: u64, level: f64, mut value: impl FnMut(&[usize]) -> Option<f64>) -> Option<Percentile> {
    if units == 0 {
        return None;
    }
    let mut rng = SplitMix64::new(seed);
    let mut pick = vec![0; units];
    let mut values = Vec::with_capacity(replications);
    for _ in 0..replications {
        pick.iter_mut().for_each(|p| *p = rng.below(units));
        values.extend(value(&pick));
    }
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let tail = (1.0 - level) / 2.0;
    let at = |p: f64| {
        let pos = p * (values.len() - 1) as f64;
        let (lo, hi) = (pos.floor() as usize, pos.ceil() as usize);
        values[lo] + (values[hi] - values[lo]) * (pos - lo as f64)
    };
    Some(Percentile { low: at(tail), high: at(1.0 - tail), undefined: replications - values.len() })
}
