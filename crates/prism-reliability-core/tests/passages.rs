//! Alphas for passages against a published example and an independent calculation.

use prism_reliability_core::passages::{analyze, paragraph, words, Document, Measure, Passage, Report, Request};
use prism_reliability_core::{analyze as rate, Settings};
use serde_json::Value as Json;

fn passages(coder: usize, all: &[(u32, u32, usize)]) -> Vec<Passage> {
    all.iter().map(|&(start, end, code)| Passage { coder, code, start: start.into(), end: end.into(), text: None }).collect()
}

fn request(coders: usize, codes: usize, documents: Vec<Document>) -> Request {
    let names = |s: &str, n: usize| (1..=n).map(|i| format!("{s}{i}")).collect();
    Request { coders: names("coder ", coders), codes: names("code ", codes), documents, settings: Settings { replications: 300, ..Settings::default() } }
}

fn document(id: &str, length: Option<f64>, passages: Vec<Passage>) -> Document {
    Document { id: id.into(), length, coders: Vec::new(), passages }
}

fn value(r: &Report, m: Measure) -> Option<f64> {
    r.values.iter().find(|v| v.measure == m).unwrap().value
}

/// Two coders and 76 positions, with the results Krippendorff publishes to three decimals.
fn published() -> Document {
    let mut all = passages(0, &[(2, 17, 0), (22, 37, 0), (58, 68, 1), (70, 75, 3)]);
    all.extend(passages(1, &[(2, 17, 0), (32, 45, 2), (45, 48, 4), (58, 63, 0), (70, 75, 3)]));
    document("d", Some(76.0), all)
}

#[test]
fn the_published_example_comes_out_as_published() {
    let r = analyze(&request(2, 5, vec![published()])).unwrap();
    for (m, theirs) in [(Measure::Overall, 0.343), (Measure::Marking, 0.337), (Measure::Coding, 0.459)] {
        let x = value(&r, m).unwrap();
        assert!((x - theirs).abs() < 0.0006, "{m:?}: {x}, published {theirs}");
    }
    assert!((r.same - 80.0 / 152.0).abs() < 1e-12);
    // One document is no basis for an interval.
    assert!(r.values.iter().all(|v| v.bootstrap.is_none()));
    let first = &r.differences[0];
    assert_eq!((first.start, first.end, &first.codes), (22.0, 32.0, &vec![Some(vec![0]), Some(vec![])]));
}

#[test]
fn a_position_by_position_calculation_in_r_agrees() {
    let cases: Vec<Json> = serde_json::from_str(include_str!("reference/passages.json")).unwrap();
    let mut compared = 0;
    for (n, c) in cases.iter().enumerate() {
        let size = |k: &str| c[k].as_u64().unwrap() as usize;
        let documents = c["documents"].as_array().unwrap().iter().enumerate().map(|(i, d)| {
            let mut doc = document(&i.to_string(), d["length"].as_f64(), Vec::new());
            for (coder, p) in d["coders"].as_array().unwrap().iter().enumerate() {
                let Some(all) = p.as_array() else { continue };
                doc.coders.push(coder);
                let at = |x: &Json, k: usize| x[k].as_u64().unwrap() as u32;
                doc.passages.extend(passages(coder, &all.iter().map(|x| (at(x, 0), at(x, 1), at(x, 2) as usize - 1)).collect::<Vec<_>>()));
            }
            doc
        });
        let r = analyze(&request(size("coders"), size("codes"), documents.collect())).unwrap();
        let mut same = |what: &str, ours: Option<f64>, theirs: &Json| {
            assert_eq!(ours.is_some(), theirs.is_number(), "case {n}, {what}: {ours:?} and {theirs}");
            if let Some((x, y)) = ours.zip(theirs.as_f64()) {
                assert!((x - y).abs() < 1e-10, "case {n}, {what}: {x}, R gives {y}");
                compared += 1;
            }
        };
        same("overall", value(&r, Measure::Overall), &c["overall"]);
        same("marking", value(&r, Measure::Marking), &c["marking"]);
        same("coding", value(&r, Measure::Coding), &c["coding"]);
        r.by_code.iter().for_each(|k| same("one code", k.value, &c["codes_alone"][k.code]));
    }
    assert!(compared > 200, "{compared}");
}

#[test]
fn units_of_one_with_nothing_left_out_give_ordinary_alpha() {
    let ratings = [[0, 0, 1], [1, 1, 1], [2, 0, 2], [0, 0, 0], [1, 2, 1], [2, 2, 2], [0, 1, 0]];
    let all = ratings.iter().enumerate().flat_map(|(i, r)| (0..3).flat_map(move |c| passages(c, &[(i as u32, i as u32 + 1, r[c])]))).collect();
    let r = analyze(&request(3, 3, vec![document("d", None, all)])).unwrap();
    let units: Vec<Json> = ratings.iter().enumerate().map(|(i, r)| serde_json::json!({"id": i.to_string(), "ratings": r})).collect();
    let plain = rate(&serde_json::from_value(serde_json::json!({"format": 1, "measurement": "nominal", "coders": ["a", "b", "c"], "units": units, "settings": {"replications": 0}})).unwrap()).unwrap();
    let alpha = plain.values.iter().find(|v| v.coefficient == prism_reliability_core::Coefficient::KrippendorffAlpha).unwrap().value.unwrap();
    for m in [Measure::Overall, Measure::Coding] {
        assert!((value(&r, m).unwrap() - alpha).abs() < 1e-12);
    }
    assert_eq!(value(&r, Measure::Marking), None);
}

#[test]
fn overlapping_codes_leave_only_what_can_be_compared() {
    let mut all = passages(0, &[(0, 10, 0), (5, 12, 1), (20, 30, 0), (25, 34, 0)]);
    all.extend(passages(1, &[(0, 10, 0), (20, 34, 0)]));
    let r = analyze(&request(2, 2, vec![document("d", Some(50.0), all)])).unwrap();
    assert_eq!((r.overlaps, r.joined), (1, 1));
    assert_eq!((value(&r, Measure::Overall), value(&r, Measure::Coding)), (None, None));
    assert!(r.values[0].undefined_because.as_ref().unwrap().contains("each code by itself"));
    assert!(value(&r, Measure::Marking).is_some());
    // The first code matches everywhere once its two overlapping passages are one.
    assert_eq!(r.by_code[0].value, Some(1.0));
    let said = paragraph(&r, &Settings::default()).unwrap();
    assert!(said.contains("one at a time, with alphas of 1.00 for \"code 1\" and ") && said.contains("|uα"), "{said}");
    assert_eq!(r.differences.iter().map(|d| (d.start, d.end)).collect::<Vec<_>>(), [(5.0, 10.0), (10.0, 12.0)]);
}

#[test]
fn intervals_come_from_resampling_documents() {
    let documents: Vec<Document> = (0..12)
        .map(|i| {
            let mut all = passages(0, &[(2, 17, 0), (22, 37, 1)]);
            all.extend(passages(1, &[(2 + i % 5, 17, 0), (22, 37 - i % 7, usize::from(i % 3 > 0))]));
            document(&i.to_string(), Some(60.0), all)
        })
        .collect();
    let mut q = request(2, 2, documents);
    q.settings.minimum = Some(0.5);
    let r = analyze(&q).unwrap();
    for v in &r.values {
        let (x, i) = (v.value.unwrap(), v.bootstrap.as_ref().unwrap());
        assert!(i.low <= x && x <= i.high, "{v:?}");
        assert!(v.against.is_some());
    }
    q.documents.truncate(4);
    assert!(analyze(&q).unwrap().values.iter().all(|v| v.bootstrap.is_none()));
}

#[test]
fn a_document_one_coder_skipped_is_not_a_disagreement_unless_said() {
    let only = document("e", Some(40.0), passages(0, &[(3, 9, 0)]));
    let mut q = request(2, 5, vec![published(), only]);
    let r = analyze(&q).unwrap();
    assert_eq!((r.compared, value(&r, Measure::Overall)), (1, value(&analyze(&request(2, 5, vec![published()])).unwrap(), Measure::Overall)));
    q.documents[1].coders = vec![1];
    let r = analyze(&q).unwrap();
    assert_eq!(r.compared, 2);
    assert!(r.differences.iter().any(|d| d.document == 1 && (d.start, d.end) == (3.0, 9.0)));
}

#[test]
fn what_cannot_be_used_is_said() {
    let bad = |d: Document| analyze(&request(2, 1, vec![d])).unwrap_err();
    assert!(bad(document("d", None, passages(0, &[(5, 5, 0)]))).contains("from 5 to 5 in \"d\""));
    assert!(bad(document("d", Some(8.0), passages(0, &[(5, 9, 0)]))).contains("past the document's length"));
    assert!(bad(document("d", None, passages(0, &[(5, 9, 0)]))).contains("nothing to compare"));
}

#[test]
fn a_stretch_shows_its_words() {
    let mut d = document("d", None, passages(0, &[(10, 21, 0)]));
    d.passages[0].text = Some("naïve words".into());
    assert_eq!(words(&d, 16.0, 21.0).as_deref(), Some("words"));
    assert_eq!(words(&d, 9.0, 21.0), None);
    d.passages[0].text = Some("cut short".into());
    assert_eq!(words(&d, 16.0, 21.0), None);
}
