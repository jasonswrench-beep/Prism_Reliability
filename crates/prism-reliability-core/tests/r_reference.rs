//! Every coefficient against R (irr, irrCAC and vcd; see `reference/make_reference.R`): point estimates and standard
//! errors to six decimal places, bootstrap intervals within bootstrap error at ten thousand resamples.

use prism_reliability_core::{analyze, Coefficient, Measurement, Rating, Request, Settings, Unit, Value, FORMAT};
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
        measurement,
        coders: (0..units[0].ratings.len()).map(|c| format!("Coder {}", c + 1)).collect(),
        categories: (k > 0).then(|| (1..=k).map(|c| c.to_string()).collect()),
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
    assert_eq!(compared, 51);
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
            let allowed = 0.15 * expected["sd"].as_f64().unwrap();
            for (what, x) in [("low", got.low), ("high", got.high)] {
                let y = expected[what].as_f64().unwrap();
                assert!((x - y).abs() < allowed, "{} {key} {what}: {x}, R gives {y} (allowed {allowed})", case["name"]);
                compared += 1;
            }
        }
    }
    assert_eq!(compared, 24);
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
