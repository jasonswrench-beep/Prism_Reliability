//! Planning a reliability check: how many units two coders should both code, and which ones.

use prismqda_stats::{dist::norm_quantile, SplitMix64};
use serde::{Deserialize, Serialize};

use crate::kappa::{kappa, Weights};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    /// The coefficient expected.
    pub expected: f64,
    /// The share of units expected in each category. They sum to 1.
    pub shares: Vec<f64>,
    /// The whole width wanted, from the low limit to the high one.
    pub width: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Needed {
    pub units: usize,
    /// How many of them to expect in the rarest category.
    pub in_rarest: f64,
}

/// The units two coders need for the interval of a nominal coefficient to have the width wanted.
///
/// It takes both coders to use the categories at the given shares, and disagreements to fall by chance: a unit gets one
/// code from both with probability `expected`, and two independent codes otherwise. The large-sample variance of kappa
/// (Fleiss, Cohen and Everitt, 1969) for that table gives the number. With equal shares, Scott's pi and Krippendorff's
/// alpha have the same large-sample variance, so the number serves for them too.
pub fn units_needed(p: &Plan) -> Result<Needed, String> {
    if !(p.expected >= 0.0 && p.expected < 1.0) {
        return Err("The expected coefficient must be at least 0 and below 1.".into());
    }
    if !(p.width > 0.0 && p.width <= 1.0) {
        return Err("The interval width must be above 0 and no more than 1.".into());
    }
    if !(p.confidence > 0.0 && p.confidence < 1.0) {
        return Err("The confidence level must be between 0 and 1.".into());
    }
    if p.shares.len() < 2 || p.shares.iter().any(|s| !(*s > 0.0 && *s < 1.0)) {
        return Err("Give a share above 0% for each of at least two categories.".into());
    }
    let total: f64 = p.shares.iter().sum();
    // Shares typed as rounded percentages may miss 100 a little.
    if (total - 1.0).abs() > 0.011 {
        return Err(format!("The categories' shares add up to {}%, not 100%.", (total * 1000.0).round() / 10.0));
    }
    let shares: Vec<f64> = p.shares.iter().map(|s| s / total).collect();
    let table: Vec<Vec<f64>> = shares
        .iter()
        .enumerate()
        .map(|(i, a)| shares.iter().enumerate().map(|(j, b)| (1.0 - p.expected) * a * b + if i == j { p.expected * a } else { 0.0 }).collect())
        .collect();
    // The table sums to 1, so this is the standard error of a single unit.
    let one = kappa(&table, Weights::None).ok_or("These shares leave no room for agreement above chance.")?.standard_error;
    let units = (2.0 * norm_quantile(0.5 + p.confidence / 2.0) * one / p.width).powi(2).ceil();
    let rarest = shares.iter().copied().fold(1.0, f64::min);
    Ok(Needed { units: units as usize, in_rarest: units * rarest })
}

/// `size` different positions out of `total`, each set equally likely, in ascending order. One seed always gives the
/// same sample.
pub fn sample(total: usize, size: usize, seed: u64) -> Result<Vec<usize>, String> {
    if size == 0 || size > total {
        return Err(format!("Choose between 1 and {total} units. The list has {total}."));
    }
    let mut rng = SplitMix64::new(seed);
    let mut all: Vec<usize> = (0..total).collect();
    for i in 0..size {
        all.swap(i, i + rng.below(total - i));
    }
    all.truncate(size);
    all.sort_unstable();
    Ok(all)
}
