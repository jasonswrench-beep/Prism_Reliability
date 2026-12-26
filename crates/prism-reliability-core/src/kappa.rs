//! Cohen's kappa for two coders, unweighted or weighted, with its asymptotic standard error (Fleiss, Cohen and Everitt,
//! 1969). The same method PrismStatistics uses.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weights {
    None,
    Linear,
    Quadratic,
}

impl Weights {
    /// Credit for a pair of categories, by their positions in a scale of `k`: 1 for a match, 0 for the farthest apart.
    pub(crate) fn between(self, a: usize, b: usize, k: usize) -> f64 {
        let d = a.abs_diff(b) as f64 / (k as f64 - 1.0).max(1.0);
        match self {
            Weights::None => f64::from(u8::from(a == b)),
            Weights::Linear => 1.0 - d,
            Weights::Quadratic => 1.0 - d * d,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Kappa {
    pub value: f64,
    /// Standard error for a confidence interval (not the one for testing kappa = 0).
    pub standard_error: f64,
}

/// Kappa of a square table of counts, `table[first coder's category][second coder's category]`. Weighted kappa measures
/// distance in positions along the table, so an ordinal scale has to include categories nobody used.
/// `None` when chance agreement is perfect or the table is empty.
pub fn kappa(table: &[Vec<f64>], weights: Weights) -> Option<Kappa> {
    let k = table.len();
    let n: f64 = table.iter().flatten().sum();
    if n == 0.0 {
        return None;
    }
    let weight = |i, j| weights.between(i, j, k);
    let rows: Vec<f64> = table.iter().map(|r| r.iter().sum::<f64>() / n).collect();
    let cols: Vec<f64> = (0..k).map(|j| table.iter().map(|r| r[j]).sum::<f64>() / n).collect();
    let cells = || (0..k).flat_map(|i| (0..k).map(move |j| (i, j)));
    let observed: f64 = cells().map(|(i, j)| weight(i, j) * table[i][j] / n).sum();
    let expected: f64 = cells().map(|(i, j)| weight(i, j) * rows[i] * cols[j]).sum();
    // One category used by both coders leaves no room above chance; rounding must not turn that into a number.
    if 1.0 - expected < 1e-12 {
        return None;
    }
    let value = (observed - expected) / (1.0 - expected);
    let row_mean: Vec<f64> = (0..k).map(|i| (0..k).map(|j| cols[j] * weight(i, j)).sum()).collect();
    let col_mean: Vec<f64> = (0..k).map(|j| (0..k).map(|i| rows[i] * weight(i, j)).sum()).collect();
    let s: f64 = cells().map(|(i, j)| table[i][j] / n * (weight(i, j) - (row_mean[i] + col_mean[j]) * (1.0 - value)).powi(2)).sum();
    let variance = (s - (value - expected * (1.0 - value)).powi(2)).max(0.0) / (n * (1.0 - expected).powi(2));
    Some(Kappa { value, standard_error: variance.sqrt() })
}
