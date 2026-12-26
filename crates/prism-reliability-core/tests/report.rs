//! What a report says beyond the coefficients, and what a request may contain.

use prism_reliability_core::{analyze, apa, drift, Cause, Coefficient, Measurement, Rating, Request, Settings, Unit, FORMAT};

fn request(measurement: Measurement, rows: &[&[&str]]) -> Request {
    Request {
        format: FORMAT,
        sent_by: None,
        measurement,
        coders: (0..rows[0].len()).map(|c| format!("Coder {}", c + 1)).collect(),
        models: Vec::new(),
        categories: None,
        code: None,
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
    assert!(kappa.formula.is_some() && kappa.bootstrap.is_some());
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

#[test]
fn with_two_categories_each_ones_alpha_is_the_whole_alpha() {
    let r = analyze(&two(Measurement::Nominal, &[("yes", "yes", 20), ("yes", "no", 5), ("no", "yes", 10), ("no", "no", 15), ("no", "", 3)])).unwrap();
    let whole = r.values.iter().find(|v| v.coefficient == Coefficient::KrippendorffAlpha).unwrap();
    for c in &r.by_category {
        assert!((c.alpha.unwrap() - whole.value.unwrap()).abs() < 1e-12);
        let (a, b) = (c.bootstrap.as_ref().unwrap(), whole.bootstrap.as_ref().unwrap());
        assert!((a.low - b.low).abs() < 1e-12 && (a.high - b.high).abs() < 1e-12);
    }
    // 20 units where both said yes, among 25 + 30 yes ratings.
    assert_eq!((r.by_category[1].ratings, r.by_category[0].ratings), (55, 45));
    assert!((r.by_category[1].specific_agreement.unwrap() - 40.0 / 55.0).abs() < 1e-12);
}

#[test]
fn ac1_counts_a_category_nobody_used() {
    let mut q = two(Measurement::Nominal, &[("a", "a", 8), ("a", "b", 2), ("b", "b", 5)]);
    let ac1 = |q: &Request| analyze(q).unwrap().values.iter().find(|v| v.coefficient == Coefficient::GwetAc1).unwrap().value.unwrap();
    let without = ac1(&q);
    q.categories = Some(vec!["a".into(), "b".into(), "c".into()]);
    assert!(ac1(&q) > without);
}

#[test]
fn intraclass_correlations_at_the_edges() {
    let icc = |rows: &[&[&str]], c| analyze(&request(Measurement::Interval, rows)).unwrap().values.into_iter().find(|v| v.coefficient == c).unwrap();
    // Raters who always agree: 1, with no F-based interval.
    let same = icc(&[&["1.1", "1.1"], &["2.3", "2.3"], &["3.7", "3.7"]], Coefficient::Icc21);
    assert_eq!((same.value, same.formula.is_none(), same.interval().is_some()), (Some(1.0), true, true));
    // A rater a constant step above the other is consistent, but does not agree.
    let step: &[&[&str]] = &[&["1", "2"], &["2", "3"], &["4", "5"]];
    assert!((icc(step, Coefficient::Icc31).value.unwrap() - 1.0).abs() < 1e-12);
    assert!(icc(step, Coefficient::Icc21).value.unwrap() < 0.9);
    let one = icc(&[&["1", "2"], &["2", ""]], Coefficient::Icc21);
    assert!(one.value.is_none() && one.undefined_because.unwrap().contains("two units"));
}

#[test]
fn the_apa_paragraph_names_the_form_of_an_intraclass_correlation() {
    use prism_reliability_core::{apa, conventions};
    let q = request(Measurement::Interval, &[&["9", "2", "5"], &["6", "1", "3"], &["8", "4", "6"], &["7", "1", "2"], &["10", "5", "6"], &["6", "2", ""]]);
    let r = analyze(&q).unwrap();
    let p = apa::paragraph(&r, &q.settings, Coefficient::Icc2k, conventions::default_for(Coefficient::Icc2k).as_ref()).unwrap();
    assert!(p.contains("The intraclass correlation for the average of three raters (two-way random effects, absolute agreement) was ICC(2,3)\u{a0}=\u{a0}."), "{p}");
    assert!(p.contains("based on the five units rated by every coder (of six)") && p.contains("Koo and Li (2016)") && p.contains("based on the F distribution") && !p.contains("ercent agreement"), "{p}");
}

#[test]
fn the_planned_number_gives_the_width_asked_for() {
    use prism_reliability_core::plan::{sample, units_needed, Plan};
    use prismqda_stats::SplitMix64;
    // Many samples of the planned size, coded the way the planner supposes. The spread of alpha over them should be the
    // one planned: 95% of a normal curve within the width.
    let plan = Plan { expected: 0.7, shares: vec![0.6, 0.3, 0.1], width: 0.2, confidence: 0.95 };
    let n = units_needed(&plan).unwrap().units;
    let mut rng = SplitMix64::new(5);
    let mut draw = |below: usize| rng.below(below);
    let code = |draw: &mut dyn FnMut(usize) -> usize| match draw(10) { 0..6 => 0, 6..9 => 1, _ => 2 };
    let alphas: Vec<f64> = (0..4000)
        .map(|_| {
            let units: Vec<[usize; 2]> = (0..n).map(|_| { let a = code(&mut draw); [a, if draw(10) < 7 { a } else { code(&mut draw) }] }).collect();
            prism_reliability_core::alpha::alpha(&units.iter().map(|u| &u[..]).collect::<Vec<_>>(), &[0.0, 1.0, 2.0], Measurement::Nominal).unwrap()
        })
        .collect();
    let mean = alphas.iter().sum::<f64>() / 4000.0;
    let sd = (alphas.iter().map(|a| (a - mean).powi(2)).sum::<f64>() / 3999.0).sqrt();
    let width = 2.0 * 1.959964 * sd;
    assert!((width - 0.2).abs() < 0.01 && (mean - 0.7).abs() < 0.01, "{n} units: width {width}, mean {mean}");

    let bad = |p: Plan, words: &str| assert!(units_needed(&p).unwrap_err().contains(words));
    bad(Plan { shares: vec![0.5, 0.4], ..plan.clone() }, "90%");
    bad(Plan { shares: vec![1.0], ..plan.clone() }, "two categories");
    bad(Plan { expected: 1.0, ..plan.clone() }, "below 1");
    bad(Plan { width: 0.0, ..plan }, "width");

    let s = sample(50, 20, 9).unwrap();
    assert!(s.len() == 20 && s.windows(2).all(|w| w[0] < w[1]) && s[19] < 50);
    assert_eq!(s, sample(50, 20, 9).unwrap());
    assert_ne!(s, sample(50, 20, 10).unwrap());
    assert_eq!(sample(3, 3, 1).unwrap(), [0, 1, 2]);
    assert!(sample(3, 4, 1).is_err() && sample(3, 0, 1).is_err());
}

/// Two codes on some units; "" is a unit the coder did not rate, and "-" one they gave no code.
fn sets(rows: &[&[&str]]) -> Request {
    let mut r = request(Measurement::Nominal, rows);
    for x in r.units.iter_mut().flat_map(|u| u.ratings.iter_mut().flatten()) {
        *x = Rating::Set(x.label().chars().filter(|c| *c != '-').map(String::from).collect());
    }
    r
}

#[test]
fn units_with_several_codes_compare_as_sets_or_one_code_at_a_time() {
    let mut r = sets(&[&["ab", "ba"], &["a", "ab"], &["b", "b"], &["-", "c"], &["c", ""], &["c", "c"]]);
    let report = analyze(&r).unwrap();
    assert!(report.several && report.pairs[0].confusion.is_empty());
    assert_eq!((report.codes.join(""), report.units_compared, report.disagreements.len()), ("abc".into(), 5, 2));
    // The order codes were given in makes no difference, and a set's name lists them.
    assert!(report.categories.contains(&"a; b".to_string()) && report.categories.contains(&"No code".to_string()));
    let p = apa::paragraph(&report, &r.settings, Coefficient::AlphaMasi, None).unwrap();
    assert!(p.contains("using three codes, and a unit could carry more than one.") && p.contains("with MASI distance, was α"), "{p}");
    assert!(p.contains("counting only identical sets of codes, was 60.0%"), "{p}");
    r.code = Some("b".into());
    let one = analyze(&r).unwrap();
    assert_eq!(one.categories, ["Applied", "Not applied"]);
    assert_eq!((one.disagreements.len(), one.codes.len(), one.by_category.len()), (1, 3, 3));
    let p = apa::paragraph(&one, &r.settings, Coefficient::CohenKappa, None).unwrap();
    assert!(p.contains("rated six units for whether the code \"b\" applied."), "{p}");
    r.code = Some("z".into());
    assert!(analyze(&r).unwrap_err().contains("No coder used"));
    r.code = None;
    r.measurement = Measurement::Ordinal;
    assert!(analyze(&r).unwrap_err().contains("nominal"));
}

#[test]
fn a_set_of_codes_reads_from_json_as_a_list() {
    let r: Request = serde_json::from_str(r#"{"format":1,"measurement":"nominal","coders":["A","B"],"units":[{"id":"1","ratings":[["x","y"],["y","x"]]},{"id":"2","ratings":[["x"],[]]}]}"#).unwrap();
    assert_eq!(analyze(&r).unwrap().disagreements.len(), 1);
}

#[test]
fn a_correlation_is_never_the_result() {
    // The second coder is always ten higher: a perfect correlation and poor agreement.
    let r = request(Measurement::Interval, &[&["1", "11"], &["2", "12"], &["3", "13"], &["5", "15"]]);
    let report = analyze(&r).unwrap();
    let value = |c| report.values.iter().find(|v| v.coefficient == c).unwrap().value.unwrap();
    assert!((value(Coefficient::Pearson) - 1.0).abs() < 1e-12 && value(Coefficient::KrippendorffAlpha) < 0.0);
    assert!(apa::paragraph(&report, &r.settings, Coefficient::Pearson, None).unwrap_err().contains("association, not agreement"));
}

#[test]
fn drift_finds_where_agreement_drops() {
    // 40 units in full agreement, then 40 at chance, with a unit only one coder rated between every two.
    let mut rows: Vec<[&str; 2]> = Vec::new();
    for i in 0..80 {
        let a = ["x", "y"][i % 2];
        rows.push([a, if i < 40 { a } else { ["x", "x", "y", "y"][i % 4] }]);
        rows.push(["x", ""]);
    }
    let r = request(Measurement::Nominal, &rows.iter().map(|r| &r[..]).collect::<Vec<_>>());
    let windows = drift::drift(&r, Coefficient::KrippendorffAlpha, 20).unwrap();
    assert_eq!(windows.len(), 61);
    assert_eq!((windows[0].from, windows[0].to, windows[0].value), (0, 38, Some(1.0)));
    assert_eq!(windows[60].to, 158);
    assert!(windows[60].value.unwrap() < 0.1);
    // Each window is the analysis of its own units.
    let part = Request { units: r.units[60..].iter().filter(|u| u.ratings[1].is_some()).take(20).cloned().collect(), ..r.clone() };
    assert_eq!(windows[30].value, analyze(&part).unwrap().values.iter().find(|v| v.coefficient == Coefficient::KrippendorffAlpha).unwrap().value);
    assert!(drift::drift(&r, Coefficient::KrippendorffAlpha, 80).unwrap_err().contains("this data has 80"));
    assert!(drift::drift(&r, Coefficient::KrippendorffAlpha, 5).is_err());
    assert!(drift::drift(&r, Coefficient::Icc21, 20).is_err());
    // One code alone, in windows where nobody used it.
    let one = Request { code: Some("y".into()), ..two(Measurement::Nominal, &[("x", "x", 30), ("y", "y", 15)]) };
    let windows = drift::drift(&one, Coefficient::KrippendorffAlpha, 15).unwrap();
    assert_eq!((windows[0].value, windows[20].value), (None, Some(1.0)));
}

#[test]
fn the_caution_is_put_in_words() {
    let r = analyze(&two(Measurement::Nominal, &[("a", "a", 90), ("a", "b", 4), ("b", "a", 4), ("b", "b", 2)])).unwrap();
    let words = r.caution().unwrap();
    assert!(words.starts_with("Percent agreement is 92.0%, but Cohen's kappa, Scott's pi and Krippendorff's alpha are low. \"a\" holds 94.0%"), "{words}");
}

#[test]
fn a_minimum_is_tested_and_put_in_words() {
    let mut q = two(Measurement::Nominal, &[("yes", "yes", 45), ("yes", "no", 5), ("no", "yes", 5), ("no", "no", 45)]);
    let against = |q: &Request, c| analyze(q).unwrap().values.into_iter().find(|v| v.coefficient == c).unwrap().against;
    assert!(against(&q, Coefficient::CohenKappa).is_none(), "nothing is tested until a minimum is set");
    q.settings.minimum = Some(0.667);
    let r = analyze(&q).unwrap();
    assert!(against(&q, Coefficient::PercentAgreement).is_none());
    // Kappa is .80 with a standard error of .06, so z is 2.217.
    let kappa = apa::paragraph(&r, &q.settings, Coefficient::CohenKappa, None).unwrap();
    assert!(kappa.contains("The value was above the minimum of .667 set for the study, z\u{a0}=\u{a0}2.22, one-sided p\u{a0}=\u{a0}.013. "), "{kappa}");
    let alpha = apa::paragraph(&r, &q.settings, Coefficient::KrippendorffAlpha, None).unwrap();
    assert!(alpha.contains("set for the study, with ") && alpha.contains("of resamples below it. "), "{alpha}");
    q.settings.minimum = Some(0.79);
    assert!(apa::paragraph(&analyze(&q).unwrap(), &q.settings, Coefficient::CohenKappa, None).unwrap().contains("was not shown to be above the minimum of .79"));
    for wrong in [0.0, 1.0, -0.2, f64::NAN] {
        q.settings.minimum = Some(wrong);
        assert!(analyze(&q).unwrap_err().contains("above 0 and below 1"));
    }
}

#[test]
fn perfect_agreement_leaves_no_test() {
    for m in [Measurement::Nominal, Measurement::Ordinal, Measurement::Interval] {
        let mut q = two(m, &[("1", "1", 5), ("2", "2", 5), ("3", "3", 4)]);
        q.settings.minimum = Some(0.7);
        for v in analyze(&q).unwrap().values {
            assert!(v.value == Some(1.0) && v.against.is_none(), "{v:?}");
        }
    }
}
