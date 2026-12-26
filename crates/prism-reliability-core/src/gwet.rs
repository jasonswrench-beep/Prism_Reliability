//! Gwet's AC1 (nominal) and AC2 (weighted, for ordinal data), for any number of coders, with missing ratings.
//!
//! Written from Gwet (2008; 2014, chapter 5): agreement by chance is judged from how evenly the categories are used, so
//! the coefficient stays steady when nearly every unit belongs to one category.

use crate::kappa::Weights;

/// `units` holds each unit's ratings as positions among `categories` categories. The number of categories in the scheme
/// changes the result, including any that nobody used. Agreement comes from units with at least two ratings, and the
/// use of categories from every rated unit. `None` when the coefficient is undefined.
pub fn gwet(units: &[&[usize]], categories: usize, weights: Weights) -> Option<f64> {
    if categories < 2 {
        return None;
    }
    let weight = |a, b| weights.between(a, b, categories);
    let (mut observed, mut compared, mut rated) = (0.0, 0.0, 0.0);
    let mut share = vec![0.0; categories];
    for u in units.iter().filter(|u| !u.is_empty()) {
        let m = u.len() as f64;
        rated += 1.0;
        u.iter().for_each(|&c| share[c] += 1.0 / m);
        if u.len() >= 2 {
            let mut sum = 0.0;
            for (i, &a) in u.iter().enumerate() {
                for &b in &u[..i] {
                    sum += 2.0 * weight(a, b);
                }
            }
            observed += sum / (m * (m - 1.0));
            compared += 1.0;
        }
    }
    if compared == 0.0 {
        return None;
    }
    let observed = observed / compared;
    let q = categories as f64;
    let all_weights: f64 = (0..categories).flat_map(|a| (0..categories).map(move |b| (a, b))).map(|(a, b)| weight(a, b)).sum();
    let spread: f64 = share.iter().map(|s| s / rated * (1.0 - s / rated)).sum();
    let chance = all_weights / (q * (q - 1.0)) * spread;
    let value = (observed - chance) / (1.0 - chance);
    (1.0 - chance > 1e-12).then_some(value)
}
