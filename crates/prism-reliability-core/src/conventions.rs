//! Published conventions for describing a coefficient in words. They are conventions, not rules: a report that uses one
//! names it. Users can replace them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Convention {
    pub name: String,
    /// As cited in the text of a sentence, such as Koo and Li (2016).
    pub cite: String,
    pub citation: String,
    /// From the lowest band up.
    pub bands: Vec<Band>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub label: String,
    /// Where the band begins; `None` for the lowest.
    pub from: Option<f64>,
    /// Whether a value of exactly `from` is in this band or the one below.
    pub includes_from: bool,
}

impl Convention {
    /// The band a value falls in.
    pub fn describe(&self, value: f64) -> Option<&Band> {
        self.bands.iter().rev().find(|b| match b.from {
            None => true,
            Some(from) => value > from || (b.includes_from && value == from),
        })
    }
}

fn convention(name: &str, year: u16, citation: &str, lowest: &str, bands: &[(f64, bool, &str)]) -> Convention {
    let mut all = vec![Band { label: lowest.into(), from: None, includes_from: false }];
    all.extend(bands.iter().map(|&(from, includes_from, label)| Band { label: label.into(), from: Some(from), includes_from }));
    Convention { name: name.into(), cite: format!("{name} ({year})"), citation: citation.into(), bands: all }
}

/// The default for Krippendorff's alpha.
pub fn krippendorff() -> Convention {
    convention(
        "Krippendorff",
        2004,
        "Krippendorff, K. (2004). Reliability in content analysis: Some common misconceptions and recommendations. Human Communication Research, 30(3), 411–433.",
        "below the lowest conceivable limit",
        &[(0.667, true, "tentative conclusions only"), (0.800, true, "reliable")],
    )
}

/// The default for Cohen's, weighted, Scott's, Fleiss' and Gwet's coefficients.
pub fn landis_koch() -> Convention {
    convention(
        "Landis and Koch",
        1977,
        "Landis, J. R., & Koch, G. G. (1977). The measurement of observer agreement for categorical data. Biometrics, 33(1), 159–174.",
        "poor",
        &[(0.0, true, "slight"), (0.20, false, "fair"), (0.40, false, "moderate"), (0.60, false, "substantial"), (0.80, false, "almost perfect")],
    )
}

/// The default for intraclass correlations.
pub fn koo_li() -> Convention {
    convention(
        "Koo and Li",
        2016,
        "Koo, T. K., & Li, M. Y. (2016). A guideline of selecting and reporting intraclass correlation coefficients for reliability research. Journal of Chiropractic Medicine, 15(2), 155–163.",
        "poor",
        &[(0.50, true, "moderate"), (0.75, true, "good"), (0.90, false, "excellent")],
    )
}

/// The convention shown unless the user chooses another. None for percent agreement and the correlations, which have no
/// convention here.
pub fn default_for(c: crate::Coefficient) -> Option<Convention> {
    use crate::Coefficient::*;
    match c {
        PercentAgreement | Pearson | Spearman => None,
        KrippendorffAlpha | AlphaMasi | AlphaJaccard => Some(krippendorff()),
        CohenKappa | KappaLinear | KappaQuadratic | ScottPi | FleissKappa | GwetAc1 | GwetAc2Linear | GwetAc2Quadratic => Some(landis_koch()),
        Icc11 | Icc21 | Icc31 | Icc1k | Icc2k | Icc3k => Some(koo_li()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_fall_in_the_published_bands() {
        let word = |c: &Convention, v: f64| c.describe(v).unwrap().label.clone();
        let k = krippendorff();
        assert_eq!([word(&k, 0.66), word(&k, 0.667), word(&k, 0.8)], ["below the lowest conceivable limit", "tentative conclusions only", "reliable"]);
        let l = landis_koch();
        assert_eq!([word(&l, -0.1), word(&l, 0.0), word(&l, 0.2), word(&l, 0.21), word(&l, 0.8), word(&l, 1.0)], ["poor", "slight", "slight", "fair", "substantial", "almost perfect"]);
        let i = koo_li();
        assert_eq!([word(&i, 0.49), word(&i, 0.5), word(&i, 0.9), word(&i, 0.91)], ["poor", "moderate", "good", "excellent"]);
    }
}
