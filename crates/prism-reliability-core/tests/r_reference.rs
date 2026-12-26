//! Every coefficient against R (irr, irrCAC, psych and vcd; see `reference/make_reference.R`): point estimates and standard
//! errors to six decimal places, bootstrap intervals within bootstrap error at ten thousand resamples.

use prism_reliability_core::plan::{units_needed, Plan};
use prism_reliability_core::{analyze, Coefficient, Measurement, Rating, Request, Settings, Test, Unit, Value, FORMAT};
use serde_json::Value as Json;

const SIX_PLACES: f64 = 5e-7;

fn read(name: &str) -> Json {
    let path = format!("{}/tests/reference/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn request(case: &Json, replications: usize) -> Request {
    let measurement: Measurement = serde_json::from_value(case["level"].clone()).unwrap();
    let k = case["categories"].as_u64().unwrap();
    let rows = case["ratings"].as_array().unwrap();
    let units: Vec<Unit> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| Unit { id: (i + 1).to_string(), text: None, ratings: row.as_array().unwrap().iter().map(|x| x.as_f64().map(Rating::Number)).collect() })
        .collect();
    Request {
        format: FORMAT,
        sent_by: None,
        models: Vec::new(),
        measurement,
        coders: (0..units[0].ratings.len()).map(|c| format!("Coder {}", c + 1)).collect(),
        categories: (k > 0).then(|| (1..=k).map(|c| c.to_string()).collect()),
        code: None,
        units,
        settings: Settings { replications, ..Settings::default() },
    }
}

fn named<'a>(list: &'a Json, name: &Json) -> Option<&'a Json> {
    list.as_array().unwrap().iter().find(|c| c["name"] == *name)
}

fn find(values: &[Value], key: &str) -> Value {
    let c: Coefficient = serde_json::from_value(Json::from(key)).unwrap();
    values.iter().find(|v| v.coefficient == c).unwrap_or_else(|| panic!("no {key}")).clone()
}

#[test]
fn point_estimates_agree_with_irr_and_irrcac_to_six_places() {
    let (cases, irr) = (read("cases.json"), read("irr.json"));
    let mut compared = 0;
    for case in cases.as_array().unwrap() {
        let report = analyze(&request(case, 0)).unwrap();
        for (key, expected) in named(&irr["cases"], &case["name"]).unwrap()["estimates"].as_object().unwrap() {
            let (got, expected) = (find(&report.values, key).value.unwrap(), expected.as_f64().unwrap());
            assert!((got - expected).abs() < SIX_PLACES, "{} {key}: {got}, R gives {expected}", case["name"]);
            compared += 1;
        }
    }
    assert_eq!(compared, 72);
}

#[test]
fn kappas_and_their_standard_errors_agree_with_vcd_to_six_places() {
    let (cases, vcd) = (read("cases.json"), read("vcd.json"));
    let mut compared = 0;
    for expected in vcd["cases"].as_array().unwrap() {
        let case = named(&cases, &expected["name"]).unwrap();
        // Each two-coder table is checked at both levels, whatever level the case itself is.
        for (level, keys) in [("nominal", &["cohen_kappa"][..]), ("ordinal", &["kappa_linear", "kappa_quadratic"][..])] {
            let mut r = request(case, 0);
            r.measurement = serde_json::from_value(Json::from(level)).unwrap();
            let report = analyze(&r).unwrap();
            for key in keys {
                let got = find(&report.values, key);
                for (what, x) in [("value", got.value), ("se", got.standard_error)] {
                    let (x, y) = (x.unwrap(), expected[key][what].as_f64().unwrap());
                    assert!((x - y).abs() < SIX_PLACES, "{} {key} {what}: {x}, R gives {y}", case["name"]);
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, 48);
}

#[test]
fn bootstrap_intervals_agree_with_r_within_bootstrap_error() {
    let (cases, irr) = (read("cases.json"), read("irr.json"));
    let mut compared = 0;
    for case in cases.as_array().unwrap().iter().filter(|c| c["boot"] == true) {
        let report = analyze(&request(case, 10_000)).unwrap();
        for (key, expected) in named(&irr["cases"], &case["name"]).unwrap()["bootstrap"].as_object().unwrap() {
            let got = find(&report.values, key).bootstrap.unwrap();
            // A 2.5% quantile of 10,000 near-normal draws has a standard error of about 0.027 standard deviations, and
            // the difference between two such quantiles 0.038. Four of those is 0.15.
            let mut allowed = 0.15 * expected["sd"].as_f64().unwrap();
            if key == "gwet_ac1" {
                // AC1's chance agreement barely moves between resamples, so its values fall in clumps one unit's agreement
                // apart, and a quantile at the edge of a clump can land on either side of the gap.
                let v = find(&report.values, key);
                let above_chance = (1.0 - report.values[0].value.unwrap()) / (1.0 - v.value.unwrap());
                allowed += 1.0 / (v.units as f64 * above_chance);
            }
            for (what, x) in [("low", got.low), ("high", got.high)] {
                let y = expected[what].as_f64().unwrap();
                assert!((x - y).abs() < allowed, "{} {key} {what}: {x}, R gives {y} (allowed {allowed})", case["name"]);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 40);
}

#[test]
fn intraclass_correlations_and_their_intervals_agree_with_irr_and_psych() {
    let (cases, irr, vcd) = (read("cases.json"), read("irr.json"), read("vcd.json"));
    let mut compared = 0;
    for expected in irr["cases"].as_array().unwrap().iter().filter(|c| !c["icc"].is_null()) {
        let report = analyze(&request(named(&cases, &expected["name"]).unwrap(), 0)).unwrap();
        for (key, e) in expected["icc"].as_object().unwrap() {
            let got = find(&report.values, key);
            let i = got.formula.unwrap();
            // The script says why these limits come from psych.
            let limits = if key == "icc2k" { named(&vcd["icc2k"], &expected["name"]).unwrap() } else { e };
            for (what, x, y) in [("value", got.value.unwrap(), &e["value"]), ("low", i.low, &limits["low"]), ("high", i.high, &limits["high"])] {
                let y = y.as_f64().unwrap();
                assert!((x - y).abs() < SIX_PLACES, "{} {key} {what}: {x}, R gives {y}", expected["name"]);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 144);
}

#[test]
fn each_category_agrees_with_irr_to_six_places() {
    let (cases, irr) = (read("cases.json"), read("irr.json"));
    let mut compared = 0;
    for expected in irr["cases"].as_array().unwrap().iter().filter(|c| !c["by_category"].is_null()) {
        let report = analyze(&request(named(&cases, &expected["name"]).unwrap(), 0)).unwrap();
        for e in expected["by_category"].as_array().unwrap() {
            let got = &report.by_category[e["category"].as_u64().unwrap() as usize - 1];
            for (x, y) in [(got.alpha, &e["alpha"]), (got.specific_agreement, &e["specific"])] {
                let (x, y) = (x.unwrap(), y.as_f64().unwrap());
                assert!((x - y).abs() < SIX_PLACES, "{} category {}: {x}, R gives {y}", expected["name"], e["category"]);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 98);
}

#[test]
fn the_planner_agrees_with_vcds_large_sample_standard_error() {
    for p in read("vcd.json")["plans"].as_array().unwrap() {
        let shares: Vec<f64> = p["shares"].as_array().unwrap().iter().map(|s| s.as_f64().unwrap()).collect();
        let plan = Plan { expected: p["expected"].as_f64().unwrap(), shares, width: p["width"].as_f64().unwrap(), confidence: 0.95 };
        assert_eq!(units_needed(&plan).unwrap().units, p["units"].as_f64().unwrap().ceil() as usize, "{p}");
    }
}

#[test]
fn published_intraclass_correlations() {
    let cases = read("cases.json");
    // Shrout and Fleiss (1979), table 4.
    let report = analyze(&request(named(&cases, &Json::from("published: Shrout and Fleiss")).unwrap(), 0)).unwrap();
    for (key, published) in [("icc11", 0.17), ("icc21", 0.29), ("icc31", 0.71), ("icc1k", 0.44), ("icc2k", 0.62), ("icc3k", 0.91)] {
        let got = find(&report.values, key).value.unwrap();
        assert!((got - published).abs() < 0.005, "{key}: {got}, published {published}");
    }
}

#[test]
fn krippendorffs_published_example() {
    let cases = read("cases.json");
    for (level, published) in [("nominal", 0.743), ("ordinal", 0.815), ("interval", 0.849), ("ratio", 0.797)] {
        let case = named(&cases, &Json::from(format!("published: Krippendorff, {level}"))).unwrap();
        let got = find(&analyze(&request(case, 0)).unwrap().values, "krippendorff_alpha").value.unwrap();
        assert!((got - published).abs() < 0.0005, "{level}: {got}, published {published}");
    }
}

#[test]
fn correlations_agree_with_r_to_six_places() {
    let (cases, more) = (read("cases.json"), read("more.json"));
    let (mut compared, mut intervals) = (0, 0);
    for e in more["correlations"].as_array().unwrap() {
        let report = analyze(&request(named(&cases, &e["name"]).unwrap(), 10_000)).unwrap();
        let mut close = |x: f64, y: &Json| {
            assert!((x - y.as_f64().unwrap()).abs() < SIX_PLACES, "{}: {x}, R gives {y}", e["name"]);
            compared += 1;
        };
        close(find(&report.values, "spearman").value.unwrap(), &e["spearman"]);
        if !e["pearson"].is_null() {
            let p = find(&report.values, "pearson");
            close(p.value.unwrap(), &e["pearson"]);
            close(p.formula.as_ref().unwrap().low, &e["low"]);
            close(p.formula.as_ref().unwrap().high, &e["high"]);
        }
        for key in ["spearman", "pearson"] {
            if let Some(b) = e.get(format!("boot_{key}")) {
                let got = find(&report.values, key).bootstrap.unwrap();
                for (x, y) in [(got.low, &b["low"]), (got.high, &b["high"])] {
                    let (y, allowed) = (y.as_f64().unwrap(), 0.15 * b["sd"].as_f64().unwrap());
                    assert!((x - y).abs() < allowed, "{} {key} bootstrap: {x}, R gives {y} (allowed {allowed})", e["name"]);
                    intervals += 1;
                }
            }
        }
    }
    assert_eq!((compared, intervals), (12, 10));
}

#[test]
fn sets_of_codes_agree_with_irrcac_to_six_places() {
    let (cases, more) = (read("sets.json"), read("more.json"));
    for (case, e) in cases.as_array().unwrap().iter().zip(more["sets"].as_array().unwrap()) {
        let set = |x: &Json| x.as_str().map(|s| Rating::Set(s.chars().map(String::from).collect()));
        let units: Vec<Unit> = case["ratings"].as_array().unwrap().iter().map(|u| Unit { id: "u".into(), text: None, ratings: u.as_array().unwrap().iter().map(set).collect() }).collect();
        let coders = (0..units[0].ratings.len()).map(|c| c.to_string()).collect();
        let r = Request { format: FORMAT, sent_by: None, measurement: Measurement::Nominal, coders, models: Vec::new(), categories: None, code: None, units, settings: Settings::default() };
        let report = analyze(&r).unwrap();
        for key in ["alpha_masi", "alpha_jaccard"] {
            let got = find(&report.values, key);
            let (x, y) = (got.value.unwrap(), e["estimates"][key].as_f64().unwrap());
            assert!((x - y).abs() < SIX_PLACES, "{} {key}: {x}, R gives {y}", case["name"]);
            if !e["boot"].is_null() {
                // Two thousand draws in R and ten thousand here: the difference has a standard error of 0.066 deviations.
                let (i, b) = (got.bootstrap.unwrap(), &e["boot"][key]);
                for (x, y) in [(i.low, &b["low"]), (i.high, &b["high"])] {
                    let (y, allowed) = (y.as_f64().unwrap(), 0.27 * b["sd"].as_f64().unwrap());
                    assert!((x - y).abs() < allowed, "{} {key} bootstrap: {x}, R gives {y} (allowed {allowed})", case["name"]);
                }
            }
        }
        // Each code as present or absent, both in the table of all codes and in a report of its own.
        for (i, (code, alpha)) in e["codes"].as_array().unwrap().iter().zip(e["alphas"].as_array().unwrap()).enumerate() {
            let (code, y) = (code.as_str().unwrap(), alpha.as_f64().unwrap());
            let alone = analyze(&Request { code: Some(code.into()), settings: Settings { replications: 0, ..Settings::default() }, ..r.clone() }).unwrap();
            assert_eq!((report.codes[i].as_str(), alone.code.as_deref()), (code, Some(code)));
            for x in [report.by_category[i].alpha.unwrap(), find(&alone.values, "krippendorff_alpha").value.unwrap()] {
                assert!((x - y).abs() < SIX_PLACES, "{} code {code}: {x}, R gives {y}", case["name"]);
            }
        }
    }
}

#[test]
fn tests_against_a_minimum_agree_with_r() {
    let (cases, expected) = (read("cases.json"), read("minimum.json"));
    let against = |e: &Json, replications: usize| {
        let mut r = request(named(&cases, &e["name"]).unwrap(), replications);
        r.settings.minimum = e["minimum"].as_f64();
        match e["coefficient"].as_str().unwrap() {
            "cohen_kappa" => r.measurement = Measurement::Nominal,
            "kappa_linear" | "kappa_quadratic" => r.measurement = Measurement::Ordinal,
            _ => {}
        }
        find(&analyze(&r).unwrap().values, e["coefficient"].as_str().unwrap()).against.unwrap()
    };
    let tests = expected["tests"].as_array().unwrap();
    for e in tests {
        let got = against(e, 0);
        let pairs = match got.test {
            Test::Z { z } => vec![("statistic", z)],
            Test::F { f, df1, df2 } => vec![("statistic", f), ("df1", df1), ("df2", df2)],
            Test::Bootstrap => panic!("{e}"),
        };
        for (what, x) in pairs.into_iter().chain([("p", got.p)]) {
            let y = e[what].as_f64().unwrap();
            assert!((x - y).abs() < SIX_PLACES * y.abs().max(1.0), "{e} {what}: {x}");
        }
    }
    let shares = expected["shares"].as_array().unwrap();
    for e in shares {
        let (got, share) = (against(e, 10_000), e["share"].as_f64().unwrap());
        // Four standard errors of the difference between two shares of ten thousand draws, and one unit for the smallest.
        let allowed = 4.0 * (2.0 * share * (1.0 - share) / 10_000.0).sqrt() + 1e-3;
        assert!(got.test == Test::Bootstrap && (got.p - share).abs() < allowed, "{e}: {}", got.p);
    }
    assert_eq!((tests.len(), shares.len()), (288, 40));
}
