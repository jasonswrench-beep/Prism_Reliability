//! The APA-style paragraph for a methods section.

use crate::conventions::Convention;
use crate::{Against, Coefficient, Measurement, Report, Settings, Test, Value};

/// A coefficient or interval limit the APA way: two decimals, no zero before the point, a true minus sign.
pub fn number(x: f64) -> String {
    fixed(x, 2)
}

/// The same with as many decimals as a table needs.
pub fn fixed(x: f64, decimals: usize) -> String {
    let s = format!("{x:.decimals$}");
    let s = if s.starts_with('-') && !s.contains(|c: char| ('1'..='9').contains(&c)) { s[1..].to_string() } else { s };
    match s.strip_prefix('-') {
        Some(rest) => format!("−{}", rest.strip_prefix('0').unwrap_or(rest)),
        None => s.strip_prefix('0').unwrap_or(&s).to_string(),
    }
}

/// A minimum as it was set: two decimals, or three when it has them, as .667 does.
pub fn minimum(x: f64) -> String {
    fixed(x, if (x * 100.0 - (x * 100.0).round()).abs() < 1e-9 { 2 } else { 3 })
}

/// The result of a test against a minimum, such as `z = 2.10, p = .018` or `1.2% of resamples below`.
pub fn tested(a: &Against) -> String {
    let p = match a.p {
        p if p < 0.001 => "p\u{a0}<\u{a0}.001".into(),
        p if p > 0.999 => "p\u{a0}>\u{a0}.999".into(),
        p => format!("p\u{a0}=\u{a0}{}", fixed(p, 3)),
    };
    let two = |x: f64| format!("{x:.2}").replace('-', "−");
    match a.test {
        Test::Z { z } => format!("z\u{a0}=\u{a0}{}, {p}", two(z)),
        Test::F { f, df1, df2 } => format!("F({df1}, {})\u{a0}=\u{a0}{}, {p}", if df2.fract() == 0.0 { df2.to_string() } else { two(df2) }, two(f)),
        Test::Bootstrap if a.p == 0.0 => "no resample below".into(),
        Test::Bootstrap if a.p < 0.001 => "under 0.1% of resamples below".into(),
        Test::Bootstrap => format!("{:.1}% of resamples below", a.p * 100.0),
    }
}

/// How a value stands to the minimum, as a sentence and a space.
pub(crate) fn against(a: &Against, confidence: f64) -> String {
    let how = if a.above(confidence) { "was above" } else { "was not shown to be above" };
    let result = if a.test == Test::Bootstrap { format!("with {} it", tested(a)) } else { tested(a).replace(", p", ", one-sided p") };
    format!("The value {how} the minimum of {} set for the study, {result}. ", minimum(a.minimum))
}

/// Whole numbers below ten in words, others in figures with thousands separators.
pub(crate) fn count(n: usize) -> String {
    const WORDS: [&str; 10] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    if let Some(w) = WORDS.get(n) {
        return (*w).into();
    }
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

pub(crate) fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn name_and_symbol(c: Coefficient, r: &Report) -> (String, String) {
    let level = match r.measurement {
        Measurement::Nominal => "nominal",
        Measurement::Ordinal => "ordinal",
        Measurement::Interval => "interval",
        Measurement::Ratio => "ratio",
    };
    let icc = |model: &str, what: &str| format!("The intraclass correlation for {what} ({model})");
    let average = format!("the average of {} raters", count(r.coders.len()));
    let absolute = "two-way random effects, absolute agreement";
    let consistent = "two-way mixed effects, consistency";
    let (name, symbol) = match c {
        Coefficient::PercentAgreement => ("Percent agreement".into(), "="),
        Coefficient::CohenKappa => ("Cohen's kappa".into(), "κ"),
        Coefficient::KappaLinear => ("Cohen's kappa with linear weights".into(), "κw"),
        Coefficient::KappaQuadratic => ("Cohen's kappa with quadratic weights".into(), "κw"),
        Coefficient::ScottPi => ("Scott's pi".into(), "π"),
        Coefficient::FleissKappa => ("Fleiss' kappa".into(), "κ"),
        Coefficient::KrippendorffAlpha => (format!("Krippendorff's alpha for {level} data"), "α"),
        Coefficient::AlphaMasi => ("Krippendorff's alpha for sets of codes, with MASI distance,".into(), "α"),
        Coefficient::AlphaJaccard => ("Krippendorff's alpha for sets of codes, with Jaccard distance,".into(), "α"),
        Coefficient::Pearson => ("Pearson's correlation".into(), "r"),
        Coefficient::Spearman => ("Spearman's correlation".into(), "ρ"),
        Coefficient::GwetAc1 => ("Gwet's first-order agreement coefficient".into(), "AC1"),
        Coefficient::GwetAc2Linear => ("Gwet's second-order agreement coefficient with linear weights".into(), "AC2"),
        Coefficient::GwetAc2Quadratic => ("Gwet's second-order agreement coefficient with quadratic weights".into(), "AC2"),
        Coefficient::Icc11 => (icc("one-way random effects", "a single rater"), "ICC(1,1)"),
        Coefficient::Icc21 => (icc(absolute, "a single rater"), "ICC(2,1)"),
        Coefficient::Icc31 => (icc(consistent, "a single rater"), "ICC(3,1)"),
        Coefficient::Icc1k => (icc("one-way random effects", &average), "ICC(1,k)"),
        Coefficient::Icc2k => (icc(absolute, &average), "ICC(2,k)"),
        Coefficient::Icc3k => (icc(consistent, &average), "ICC(3,k)"),
    };
    // The k of an averaged form is reported as the number of raters.
    (name, symbol.replace('k', &r.coders.len().to_string()))
}

/// Which units a coefficient could use.
fn units_used(v: &Value, r: &Report) -> String {
    let rule = match v.coefficient {
        Coefficient::KrippendorffAlpha | Coefficient::AlphaMasi | Coefficient::AlphaJaccard | Coefficient::ScottPi | Coefficient::PercentAgreement | Coefficient::GwetAc1 | Coefficient::GwetAc2Linear | Coefficient::GwetAc2Quadratic => "with at least two ratings",
        _ if r.coders.len() > 2 => "rated by every coder",
        _ => "rated by both coders",
    };
    format!("the {} units {rule} (of {})", count(v.units), count(r.units))
}

/// The paragraph for one coefficient, with percent agreement beside it. The value is described in words only when a
/// convention is given, and then the convention is named and cited. An error says why there is nothing to report.
pub fn paragraph(r: &Report, settings: &Settings, main: Coefficient, convention: Option<&Convention>) -> Result<String, String> {
    if main == Coefficient::PercentAgreement {
        return Err("Percent agreement is reported beside another coefficient, never alone, because it ignores agreement by chance.".into());
    }
    if main.is_correlation() {
        return Err("A correlation shows association, not agreement: it stays high when one coder rates every unit higher than the other.".into());
    }
    let v = r.values.iter().find(|v| v.coefficient == main).ok_or("That coefficient does not suit this data.")?;
    let (name, symbol) = name_and_symbol(main, r);
    let Some(value) = v.value else {
        return Err(format!("{name} is undefined here. {}", v.undefined_because.as_deref().unwrap_or_default()));
    };
    let mut p = format!("{} coders rated {} units", capital(&count(r.coders.len())), count(r.units));
    match r.measurement {
        _ if r.code.is_some() => p += &format!(" for whether the code \"{}\" applied. ", r.code.as_deref().unwrap_or_default()),
        _ if r.several => p += &format!(" using {} codes, and a unit could carry more than one. ", count(r.codes.len())),
        Measurement::Nominal | Measurement::Ordinal => p += &format!(" using {} categories. ", count(r.categories.len())),
        _ => p += ". ",
    }
    p += &format!("{name} was {symbol}\u{a0}=\u{a0}{}", number(value));
    let level = format!("{}", (settings.confidence * 1000.0).round() / 10.0);
    if let Some(i) = v.interval() {
        p += &format!(", {level}% CI [{}, {}]", number(i.low), number(i.high));
    }
    if v.units < r.units {
        p += &format!(", based on {}", units_used(v, r));
    }
    p += ". ";
    if let Some(a) = &v.against {
        p += &against(a, settings.confidence);
    }
    // Measured numbers seldom match exactly, so the share that do says nothing.
    let categorical = matches!(r.measurement, Measurement::Nominal | Measurement::Ordinal);
    if let Some(a) = r.values.iter().find(|v| categorical && v.coefficient == Coefficient::PercentAgreement).and_then(|v| v.value) {
        let how = if r.coders.len() > 2 { "Average pairwise percent agreement" } else { "Percent agreement" };
        let how = if r.several { format!("{how}, counting only identical sets of codes,") } else { how.into() };
        p += &format!("{how} was {:.1}%. ", a * 100.0);
    }
    if let Some((c, band)) = convention.and_then(|c| Some((c, c.describe(value)?))) {
        p += &format!("By the convention of {}, this value is described as \"{}.\" ", c.cite, band.label);
    }
    if main.is_icc() && v.formula.is_some() {
        p += "The confidence interval is based on the F distribution. ";
    } else if v.interval().is_some() {
        p += &format!("The confidence interval is a percentile bootstrap interval from {} resamples of units. ", count(settings.replications));
    }
    p += &format!("Results were computed with Prism Reliability (Version {}).", r.version);
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_apa_style() {
        assert_eq!([number(0.8134), number(-0.0712), number(1.0), number(-0.001), number(-1.0)], [".81", "−.07", "1.00", ".00", "−1.00"]);
        assert_eq!([minimum(0.7), minimum(0.667)], [".70", ".667"]);
        assert_eq!([count(2), count(10), count(1234), count(10_000)], ["two", "10", "1,234", "10,000"]);
    }
}
