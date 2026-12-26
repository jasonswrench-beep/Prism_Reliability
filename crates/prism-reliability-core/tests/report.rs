//! What a report says beyond the coefficients, and what a request may contain.

use prism_reliability_core::{analyze, Cause, Coefficient, Measurement, Rating, Request, Settings, Unit, FORMAT};

fn request(measurement: Measurement, rows: &[&[&str]]) -> Request {
    Request {
        format: FORMAT,
        sent_by: None,
        measurement,
        coders: (0..rows[0].len()).map(|c| format!("Coder {}", c + 1)).collect(),
        categories: None,
        units: rows
            .iter()
            .enumerate()
            .map(|(i, r)| Unit { id: format!("U{}", i + 1), text: None, ratings: r.iter().map(|x| (!x.is_empty()).then(|| Rating::Label(x.to_string()))).collect() })
            .collect(),
        settings: Settings { replications: 200, ..Settings::default() },
    }
}

fn table(cells: &[(&'static str, &'static str, usize)]) -> Vec<[&'static str; 2]> {
    cells.iter().flat_map(|&(a, b, n)| vec![[a, b]; n]).collect()
}

fn two(m: Measurement, cells: &[(&'static str, &'static str, usize)]) -> Request {
    let rows = table(cells);
    request(m, &rows.iter().map(|r| &r[..]).collect::<Vec<_>>())
}

#[test]
fn a_known_table_with_its_confusion_and_disagreements() {
    let r = analyze(&two(Measurement::Nominal, &[("yes", "yes", 20), ("yes", "no", 5), ("no", "yes", 10), ("no", "no", 15)])).unwrap();
    let get = |c| r.values.iter().find(|v| v.coefficient == c).unwrap();
    assert!((get(Coefficient::PercentAgreement).value.unwrap() - 0.7).abs() < 1e-12);
    let kappa = get(Coefficient::CohenKappa);
    assert!((kappa.value.unwrap() - 0.4).abs() < 1e-12);
    assert!(kappa.asymptotic.is_some() && kappa.bootstrap.is_some());
    assert_eq!(r.categories, ["no", "yes"]);
    assert_eq!(r.pairs[0].confusion, [[15, 10], [5, 20]]);
    assert_eq!(r.disagreements.len(), 15);
    assert_eq!(r.disagreements[0].unit, 20);
    assert!(r.warning.is_none());
}

#[test]
fn every_value_has_an_interval_at_every_level() {
    for m in [Measurement::Nominal, Measurement::Ordinal, Measurement::Interval, Measurement::Ratio] {
        for rows in [&[&["1", "1"][..], &["2", "3"], &["3", "3"], &["2", "2"], &["1", "2"]][..], &[&["1", "1", "1"][..], &["2", "3", ""], &["3", "3", "3"], &["2", "2", "1"], &["", "2", "2"]]] {
            for v in analyze(&request(m, rows)).unwrap().values {
                assert!(v.value.is_some() && v.bootstrap.is_some(), "{m:?} {v:?}");
            }
        }
    }
}

#[test]
fn high_agreement_beside_low_kappa_names_the_cause() {
    let skewed = analyze(&two(Measurement::Nominal, &[("a", "a", 90), ("a", "b", 4), ("b", "a", 4), ("b", "b", 2)])).unwrap().warning.unwrap();
    assert_eq!(skewed.causes, [Cause::SkewedCategories]);
    assert!(skewed.low.contains(&Coefficient::CohenKappa) && skewed.low.contains(&Coefficient::KrippendorffAlpha));
    assert!((skewed.largest_share - 0.94).abs() < 1e-12);
    let biased = analyze(&two(Measurement::Nominal, &[("a", "a", 80), ("a", "b", 18), ("b", "a", 0), ("b", "b", 2)])).unwrap().warning.unwrap();
    assert!(biased.causes.contains(&Cause::CoderBias));
    assert!((biased.coder_bias - 0.18).abs() < 1e-12);
}

#[test]
fn one_category_leaves_corrected_coefficients_undefined_with_a_reason() {
    for m in [Measurement::Nominal, Measurement::Ordinal, Measurement::Interval, Measurement::Ratio] {
        let r = analyze(&two(m, &[("0", "0", 7)])).unwrap();
        assert_eq!(r.values[0].value, Some(1.0));
        for v in &r.values[1..] {
            assert!(v.value.is_none() && v.undefined_because.is_some() && v.bootstrap.is_none(), "{m:?} {v:?}");
        }
    }
}

#[test]
fn a_ratio_scale_may_include_zero() {
    let r = analyze(&two(Measurement::Ratio, &[("0", "0", 3), ("0", "1", 1), ("2", "2", 3)])).unwrap();
    assert!(r.values.last().unwrap().value.is_some());
}

#[test]
fn a_unit_text_and_request_survive_json() {
    let mut r = two(Measurement::Nominal, &[("a", "a", 2), ("a", "b", 1)]);
    r.sent_by = Some("PrismQDA".into());
    r.units[2].text = Some("The words of the unit".into());
    r.units[0].ratings[1] = None;
    let text = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<Request>(&text).unwrap(), r);
    // The smallest request another program can send.
    let small = r#"{"format":1,"measurement":"ordinal","coders":["A","B"],"units":[{"id":"1","ratings":[1,2]},{"id":"2","ratings":[3,3]},{"id":"3","ratings":[null,3]}]}"#;
    let report = analyze(&serde_json::from_str(small).unwrap()).unwrap();
    assert_eq!((report.units, report.units_compared), (3, 2));
}

#[test]
fn unusable_requests_are_refused_in_plain_words() {
    let base = || two(Measurement::Nominal, &[("a", "a", 2), ("a", "b", 1)]);
    let refused = |r: Request, words: &str| {
        let e = analyze(&r).unwrap_err();
        assert!(e.contains(words), "{e}");
    };
    refused(Request { format: 2, ..base() }, "format 2");
    refused(Request { coders: vec!["A".into()], ..base() }, "two coders");
    refused(Request { units: vec![], ..base() }, "no units");
    refused(Request { coders: vec!["A".into(), "B".into(), "C".into()], ..base() }, "U1");
    refused(Request { measurement: Measurement::Ordinal, ..base() }, "lowest to highest");
    refused(Request { measurement: Measurement::Interval, ..base() }, "not a number");
    refused(Request { categories: Some(vec!["a".into()]), ..base() }, "not one of the categories");
    refused(Request { categories: Some(vec!["a".into(), "a".into()]), ..base() }, "twice");
    refused(two(Measurement::Ratio, &[("-1", "1", 2)]), "negative");
    let mut nan = base();
    nan.units[0].ratings[0] = Some(Rating::Number(f64::NAN));
    refused(nan, "not a finite number");
}

#[test]
fn the_apa_paragraph_names_what_the_specification_asks_for() {
    use prism_reliability_core::{apa, conventions};
    let mut q = two(Measurement::Nominal, &[("yes", "yes", 20), ("yes", "no", 5), ("no", "yes", 10), ("no", "no", 15), ("no", "", 2)]);
    q.settings.replications = 1000;
    let r = analyze(&q).unwrap();
    let c = conventions::default_for(Coefficient::CohenKappa).unwrap();
    let p = apa::paragraph(&r, &q.settings, Coefficient::CohenKappa, Some(&c)).unwrap();
    assert!(p.starts_with("Two coders rated 52 units using two categories. Cohen's kappa was κ\u{a0}=\u{a0}.40, 95% CI [."), "{p}");
    assert!(p.contains("], based on the 50 units rated by both coders (of 52). Percent agreement was 70.0%. By the convention of Landis and Koch (1977), this value is described as \"fair.\""), "{p}");
    assert!(p.contains("1,000 resamples") && p.ends_with(&format!("(Version {}).", r.version)), "{p}");
    // Without a convention nothing is said about how good the value is.
    assert!(!apa::paragraph(&r, &q.settings, Coefficient::CohenKappa, None).unwrap().contains("described"));
    assert!(apa::paragraph(&r, &q.settings, Coefficient::PercentAgreement, None).unwrap_err().contains("never alone"));
    let flat = two(Measurement::Nominal, &[("a", "a", 5)]);
    assert!(apa::paragraph(&analyze(&flat).unwrap(), &flat.settings, Coefficient::KrippendorffAlpha, None).unwrap_err().contains("undefined"));
}
