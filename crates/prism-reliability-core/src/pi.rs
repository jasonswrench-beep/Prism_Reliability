//! Scott's pi (1955), and Fleiss' kappa (1971), which carries it to three or more coders.

/// `units` holds each unit's ratings as positions among `categories` categories. Agreement comes from units with at least
/// two ratings, and the use of categories from every rated unit. `None` with fewer than `least` units to compare, or
/// when everyone uses one category.
pub fn pi<'a>(units: impl Iterator<Item = &'a [usize]>, categories: usize, least: usize) -> Option<f64> {
    let (mut observed, mut compared, mut rated) = (0.0, 0.0, 0.0);
    let mut share = vec![0.0; categories];
    for u in units.filter(|u| !u.is_empty()) {
        let m = u.len() as f64;
        rated += 1.0;
        u.iter().for_each(|&c| share[c] += 1.0 / m);
        if u.len() >= 2 {
            let same: usize = (0..u.len()).map(|i| u[..i].iter().filter(|b| **b == u[i]).count()).sum();
            observed += 2.0 * same as f64 / (m * (m - 1.0));
            compared += 1.0;
        }
    }
    if compared < least as f64 {
        return None;
    }
    let chance: f64 = share.iter().map(|s| (s / rated).powi(2)).sum();
    (1.0 - chance > 1e-12).then(|| (observed / compared - chance) / (1.0 - chance))
}
