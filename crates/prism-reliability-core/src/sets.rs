//! How different two sets of codes are, where a unit can carry several codes: 0 for the same set, 1 for nothing in common.

/// Jaccard distance: the share of all the codes in either set that is not in both.
pub fn jaccard(a: &[usize], b: &[usize]) -> f64 {
    let both = a.iter().filter(|x| b.contains(x)).count();
    let either = a.len() + b.len() - both;
    if either == 0 { 0.0 } else { 1.0 - both as f64 / either as f64 }
}

/// Passonneau's (2006) MASI distance. Jaccard's likeness counts in full for the same set, two thirds when one set holds the
/// other, and one third when each has a code the other lacks.
pub fn masi(a: &[usize], b: &[usize]) -> f64 {
    let both = a.iter().filter(|x| b.contains(x)).count();
    let kind = match (both == a.len(), both == b.len()) {
        (true, true) => 1.0,
        (true, false) | (false, true) => 2.0 / 3.0,
        _ => 1.0 / 3.0,
    };
    1.0 - (1.0 - jaccard(a, b)) * kind
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distances_between_sets() {
        assert_eq!([masi(&[0, 1], &[0, 1]), masi(&[0], &[1]), masi(&[], &[]), masi(&[], &[1])], [0.0, 1.0, 0.0, 1.0]);
        // One of two codes shared, one set inside the other; then one of three, neither inside the other.
        assert!((masi(&[0], &[0, 1]) - 2.0 / 3.0).abs() < 1e-12 && (jaccard(&[0], &[0, 1]) - 0.5).abs() < 1e-12);
        assert!((masi(&[0, 2], &[0, 1]) - 8.0 / 9.0).abs() < 1e-12);
    }
}
