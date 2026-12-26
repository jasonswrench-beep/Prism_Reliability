//! The APA-style paragraph for a methods section.

use crate::conventions::Convention;
use crate::{Coefficient, Measurement, Report, Settings, Value};

/// A coefficient or interval limit the APA way: two decimals, no zero before the point, a true minus sign.
pub fn number(x: f64) -> String {
    let s = format!("{x:.2}");
    let s = if s == "-0.00" { "0.00".into() } else { s };
    match s.strip_prefix('-') {
        Some(rest) => format!("−{}", rest.strip_prefix('0').unwrap_or(rest)),
        None => s.strip_prefix('0').unwrap_or(&s).to_string(),
    }
}

/// Whole numbers below ten in words, others in figures with thousands separators.
fn count(n: usize) -> String {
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

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn name_and_symbol(c: Coefficient, m: Measurement) -> (String, &'static str) {
    let level = match m {
        Measurement::Nominal => "nominal",
        Measurement::Ordinal => "ordinal",
        Measurement::Interval => "interval",
        Measurement::Ratio => "ratio",
    };
    match c {
        Coefficient::PercentAgreement => ("Percent agreement".into(), "="),
        Coefficient::CohenKappa => ("Cohen's kappa".into(), "κ"),
        Coefficient::KappaLinear => ("Cohen's kappa with linear weights".into(), "κw"),
        Coefficient::KappaQuadratic => ("Cohen's kappa with quadratic weights".into(), "κw"),
        Coefficient::ScottPi => ("Scott's pi".into(), "π"),
        Coefficient::FleissKappa => ("Fleiss' kappa".into(), "κ"),
        Coefficient::KrippendorffAlpha => (format!("Krippendorff's alpha for {level} data"), "α"),
    }
}

/// Which units a coefficient could use.
fn units_used(v: &Value, r: &Report) -> String {
    let rule = match v.coefficient {
        Coefficient::KrippendorffAlpha | Coefficient::ScottPi | Coefficient::PercentAgreement => "with at least two ratings",
        Coefficient::FleissKappa => "rated by every coder",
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
    let v = r.values.iter().find(|v| v.coefficient == main).ok_or("That coefficient does not suit this data.")?;
    let (name, symbol) = name_and_symbol(main, r.measurement);
    let Some(value) = v.value else {
        return Err(format!("{name} is undefined here. {}", v.undefined_because.as_deref().unwrap_or_default()));
    };
    let mut p = format!("{} coders rated {} units", capital(&count(r.coders.len())), count(r.units));
    match r.measurement {
        Measurement::Nominal | Measurement::Ordinal => p += &format!(" using {} categories. ", count(r.categories.len())),
        _ => p += ". ",
    }
    p += &format!("{name} was {symbol}\u{a0}=\u{a0}{}", number(value));
    let level = format!("{}", (settings.confidence * 1000.0).round() / 10.0);
    if let Some(i) = &v.bootstrap {
        p += &format!(", {level}% CI [{}, {}]", number(i.low), number(i.high));
    }
    if v.units < r.units {
        p += &format!(", based on {}", units_used(v, r));
    }
    p += ". ";
    if let Some(a) = r.values.iter().find(|v| v.coefficient == Coefficient::PercentAgreement).and_then(|v| v.value) {
        let how = if r.coders.len() > 2 { "Average pairwise percent agreement" } else { "Percent agreement" };
        p += &format!("{how} was {:.1}%. ", a * 100.0);
    }
    if let Some((c, band)) = convention.and_then(|c| Some((c, c.describe(value)?))) {
        p += &format!("By the convention of {}, this value is described as \"{}.\" ", c.cite, band.label);
    }
    if v.bootstrap.is_some() {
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
        assert_eq!([count(2), count(10), count(1234), count(10_000)], ["two", "10", "1,234", "10,000"]);
    }
}
