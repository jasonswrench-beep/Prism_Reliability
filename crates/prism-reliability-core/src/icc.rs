//! The six intraclass correlations of Shrout and Fleiss (1979), with the F-based intervals of McGraw and Wong (1996).

use prismqda_stats::dist::{f_quantile, f_sf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// Each unit has its own raters: ICC(1,·).
    OneWay,
    /// Raters stand for a larger pool, and differences in their averages count as disagreement: ICC(2,·).
    TwoWayRandom,
    /// These raters are the only ones of interest, and differences in their averages are ignored: ICC(3,·).
    TwoWayMixed,
}

/// The mean squares of a table of units by raters.
#[derive(Debug, Clone, PartialEq)]
pub struct Icc {
    units: f64,
    raters: f64,
    between_units: f64,
    within_units: f64,
    between_raters: f64,
    residual: f64,
}

impl Icc {
    /// `rows` holds units rated by every rater. `None` with fewer than two units or raters, or when nothing varies.
    pub fn new(rows: &[&[f64]]) -> Option<Icc> {
        let (n, k) = (rows.len(), rows.first()?.len());
        if n < 2 || k < 2 {
            return None;
        }
        let (units, raters) = (n as f64, k as f64);
        let unit_mean: Vec<f64> = rows.iter().map(|r| r.iter().sum::<f64>() / raters).collect();
        let rater_mean: Vec<f64> = (0..k).map(|j| rows.iter().map(|r| r[j]).sum::<f64>() / units).collect();
        let grand = unit_mean.iter().sum::<f64>() / units;
        let (mut within, mut residual, mut largest) = (0.0, 0.0, 0.0f64);
        for (r, m) in rows.iter().zip(&unit_mean) {
            for (x, c) in r.iter().zip(&rater_mean) {
                within += (x - m).powi(2);
                residual += (x - m - c + grand).powi(2);
                largest = largest.max(x.abs());
            }
        }
        // Equal numbers can leave a trace of rounding, which must not pass for variation.
        let clean = |mean_square: f64| if mean_square <= (1e-12 * largest).powi(2) { 0.0 } else { mean_square };
        let square = |means: &[f64]| means.iter().map(|m| (m - grand).powi(2)).sum::<f64>();
        let icc = Icc {
            units,
            raters,
            between_units: clean(raters * square(&unit_mean) / (units - 1.0)),
            within_units: clean(within / (units * (raters - 1.0))),
            between_raters: clean(units * square(&rater_mean) / (raters - 1.0)),
            residual: clean(residual / ((units - 1.0) * (raters - 1.0))),
        };
        (icc.between_units > 0.0 || icc.within_units > 0.0).then_some(icc)
    }

    /// The correlation for one rater's rating, or for the average of all the raters.
    pub fn value(&self, model: Model, average: bool) -> Option<f64> {
        let Icc { units: n, raters: k, between_units: b, within_units: w, between_raters: r, residual: e } = *self;
        let v = match (model, average) {
            (Model::OneWay, false) => (b - w) / (b + (k - 1.0) * w),
            (Model::OneWay, true) => (b - w) / b,
            (Model::TwoWayRandom, false) => (b - e) / (b + (k - 1.0) * e + k / n * (r - e)),
            (Model::TwoWayRandom, true) => (b - e) / (b + (r - e) / n),
            (Model::TwoWayMixed, false) => (b - e) / (b + (k - 1.0) * e),
            (Model::TwoWayMixed, true) => (b - e) / b,
        };
        v.is_finite().then_some(v)
    }

    /// The F test of McGraw and Wong (1996) that the correlation is above `minimum`: F, its degrees of freedom and the
    /// one-sided p. `None` when raters agree perfectly, which leaves nothing to test against.
    pub fn above(&self, model: Model, average: bool, minimum: f64) -> Option<(f64, (f64, f64), f64)> {
        let Icc { units: n, raters: k, between_units: b, within_units: w, between_raters: r, residual: e } = *self;
        // The variance between units over the variance of one rating's error, times the raters, at the minimum.
        let ratio = if average { 1.0 } else { k } * minimum / (1.0 - minimum);
        let (error, df) = match model {
            Model::OneWay => (w * (1.0 + ratio), n * (k - 1.0)),
            Model::TwoWayMixed => (e * (1.0 + ratio), (n - 1.0) * (k - 1.0)),
            Model::TwoWayRandom => {
                let (from_raters, from_residual) = (ratio / n * r, (1.0 + ratio * (n - 1.0) / n) * e);
                (from_raters + from_residual, satterthwaite(from_raters, from_residual, n, k))
            }
        };
        let f = b / error;
        f.is_finite().then(|| (f, (n - 1.0, df), f_sf(f, n - 1.0, df)))
    }

    /// `None` when raters agree so perfectly that the F ratio has no upper bound.
    pub fn interval(&self, model: Model, average: bool, confidence: f64) -> Option<(f64, f64)> {
        let Icc { units: n, raters: k, between_units: b, within_units: w, between_raters: r, residual: e } = *self;
        let p = 0.5 + confidence / 2.0;
        let one = match model {
            Model::OneWay | Model::TwoWayMixed => {
                let (error, df) = if model == Model::OneWay { (w, n * (k - 1.0)) } else { (e, (n - 1.0) * (k - 1.0)) };
                if error == 0.0 {
                    return None;
                }
                let f = b / error;
                let limit = |f: f64| (f - 1.0) / (f + k - 1.0);
                (limit(f / f_quantile(p, n - 1.0, df)), limit(f * f_quantile(p, df, n - 1.0)))
            }
            Model::TwoWayRandom => {
                let rho = self.value(model, false)?;
                if e == 0.0 || rho >= 1.0 {
                    return None;
                }
                let from_raters = k * rho / (n * (1.0 - rho)) * r;
                let from_residual = (1.0 + k * rho * (n - 1.0) / (n * (1.0 - rho))) * e;
                let df = satterthwaite(from_raters, from_residual, n, k);
                let rest = k * r + (k * n - k - n) * e;
                let (low, high) = (f_quantile(p, n - 1.0, df), f_quantile(p, df, n - 1.0));
                (n * (b - low * e) / (low * rest + n * b), n * (high * b - e) / (rest + n * high * b))
            }
        };
        // The average's limits follow from the single rating's by the Spearman-Brown formula.
        let step_up = |x: f64| if average { k * x / (1.0 + (k - 1.0) * x) } else { x };
        let (low, high) = (step_up(one.0), step_up(one.1));
        (low.is_finite() && high.is_finite()).then_some((low, high))
    }
}

/// Satterthwaite's degrees of freedom for the raters and the residual together.
fn satterthwaite(from_raters: f64, from_residual: f64, units: f64, raters: f64) -> f64 {
    (from_raters + from_residual).powi(2) / (from_raters.powi(2) / (raters - 1.0) + from_residual.powi(2) / ((units - 1.0) * (raters - 1.0)))
}
