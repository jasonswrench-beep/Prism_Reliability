//! Projects keep what they are given, refuse damaged files, and report the same numbers in every format.

use std::collections::BTreeMap;
use std::io::Read;

use prism_reliability_core::passages::Measure;
use prism_reliability_core::{Coefficient, Measurement, Settings};
use prism_reliability_import::{read, suggest, suggest_positions, Layout, Mapping, Resolution};
use prism_reliability_project::report::{self, Format, Parts, Plan};
use prism_reliability_project::{drift, in_print, log, on_screen, Details, PassageCheck, Project, Round, Source};

fn round(name: &str, codebook: &str, rows: &[(&str, &str, &str)]) -> Round {
    let mut csv = String::from("unit,text,Ada,Ben\n");
    rows.iter().enumerate().for_each(|(i, (t, a, b))| csv += &format!("{},{t},{a},{b}\n", i + 1));
    let table = read("r.csv", csv.as_bytes(), None).unwrap();
    let m = Mapping { settings: Settings { replications: 200, ..Settings::default() }, ..suggest(&table) };
    let details = Details { name: name.into(), date: "2026-12-06".into(), codebook: codebook.into(), note: String::new() };
    Round::new(details, Source::Table { name: "r.csv".into(), table }, m, BTreeMap::new(), Coefficient::KrippendorffAlpha, true).unwrap()
}

fn many(n: usize, wrong: usize) -> Vec<(&'static str, &'static str, &'static str)> {
    (0..n).map(|i| { let a = ["praise", "blame"][i % 2]; ("Some <words> & more", a, if i % wrong == 0 { ["blame", "praise"][i % 2] } else { a }) }).collect()
}

fn project() -> Project {
    let mut first = round("Round 1", "v1", &many(40, 3));
    first.decided.insert(0, Resolution { code: "praise".into(), reason: "Tone".into() });
    Project { threshold: Some(0.667), rounds: vec![first, round("Round 2", "v2", &many(60, 12))], ..Project::default() }
}

fn plan() -> Plan {
    Plan { title: "Coding <of> comments".into(), opening: "First.\n\nSecond.".into(), date: "2026-12-26".into(), window: 15, follow: None, parts: Parts { log: true, write_up: true, coefficients: true, categories: true, pairs: true, confusion: true, drift: true, disagreements: true } }
}

#[test]
fn a_project_comes_back_as_it_was_saved() {
    let p = project();
    let back = Project::read(&p.write().unwrap()).unwrap();
    assert_eq!(back, p);
    assert_eq!(back.rounds[0].resolution(0).code, "praise");
}

#[test]
fn damaged_and_foreign_files_are_refused() {
    assert!(Project::read(b"{\"format\":1}").unwrap_err().contains("not a Prism Reliability project"));
    assert!(Project::read(b"PK").is_err());
    let mut p = project();
    p.format = 4;
    assert!(Project::read(&serde_json::to_vec(&p).unwrap()).unwrap_err().contains("format 4"));
    let damage = |f: fn(&mut Round)| {
        let mut p = project();
        f(&mut p.rounds[1]);
        assert!(Project::read(&p.write().unwrap()).unwrap_err().contains("\"Round 2\" in this project is damaged"));
    };
    damage(|r| r.mapping.layout = Layout::Matrix { coders: vec![2, 9] });
    damage(|r| r.mapping.layout = Layout::PrismQda { overlapping: false });
    damage(|r| r.report.disagreements[0].unit = 999);
    damage(|r| r.report.categories.clear());
    damage(|r| r.lead = Coefficient::Icc21);
    damage(|r| { if let Source::Table { table, .. } = &mut r.source { table.rows[3].pop(); } });
}

#[test]
fn the_log_sets_rounds_side_by_side() {
    let p = project();
    let l = log::log(&p, None, on_screen).unwrap();
    let alpha = |i: usize| p.rounds[i].report.values.iter().find(|v| v.coefficient == Coefficient::KrippendorffAlpha).unwrap().value.unwrap();
    assert_eq!(l.coefficient, Coefficient::KrippendorffAlpha);
    assert_eq!(l.rows[1].change, Some(alpha(1) - alpha(0)));
    assert_eq!((l.rows[0].below, l.rows[1].below), (true, false));
    assert!(l.changes[0].starts_with(&format!("Round 2 is {} higher than Round 1.", on_screen(alpha(1) - alpha(0)))), "{:?}", l.changes);
    assert!(l.changes[0].ends_with("The codebook changed from v1 to v2 between them."));
    assert!(l.cautions.is_empty());
    assert_eq!(l.codes.len(), 2);
    // A coefficient only some rounds have still makes a log, and says which lack it.
    let mut p = p;
    p.rounds[1].report.measurement = Measurement::Ordinal;
    p.rounds[1].report.values.retain(|v| v.coefficient != Coefficient::CohenKappa);
    p.rounds[1].report.coders[0] = "Cy".into();
    let l = log::log(&p, Some(Coefficient::CohenKappa), on_screen).unwrap();
    assert_eq!(l.cautions.len(), 3);
    assert!(l.cautions[2].contains("Cohen's kappa has no value for Round 2"));
    assert_eq!(*l.options.last().unwrap(), Coefficient::CohenKappa);
    assert!(log::log(&Project::default(), None, on_screen).is_none());
}

#[test]
fn drift_is_put_in_words() {
    let mut rows = many(30, 100);
    rows.extend(many(30, 2));
    let r = round("Round 1", "", &rows).request().unwrap();
    let d = drift::follow(&r, Coefficient::KrippendorffAlpha, 15, Some(0.8), on_screen).unwrap();
    assert!(d.findings[0].starts_with("Agreement was lowest, at"), "{:?}", d.findings);
    assert!(d.findings[1].starts_with("It fell below the threshold of 0.800 in "), "{:?}", d.findings);
    assert!(d.windows.last().unwrap().below && !d.windows[5].below);
    assert!(drift::follow(&r, Coefficient::KrippendorffAlpha, 15, None, on_screen).unwrap().findings.len() == 1);
}

#[test]
fn every_format_is_written() {
    let p = project();
    let html = String::from_utf8(report::write(&p, &plan(), Format::Html).unwrap()).unwrap();
    assert!(html.contains("<h1>Coding &lt;of&gt; comments</h1>") && html.contains("December 26, 2026") && html.contains("Some &lt;words&gt; &amp; more"));
    assert!(html.contains("Krippendorff, K. (2004)") && html.contains("The threshold, .667, was set by the research team."));
    let alpha = p.rounds[1].report.values.iter().find(|v| v.coefficient == Coefficient::KrippendorffAlpha).unwrap().value.unwrap();
    assert!(html.contains(&in_print(alpha)));

    let docx = report::write(&p, &plan(), Format::Docx).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(docx)).unwrap();
    let mut xml = String::new();
    z.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
    assert!(xml.contains("Coding &lt;of&gt; comments") && xml.contains(&in_print(alpha)) && xml.contains("<w:tblHeader/>"));
    assert!(z.by_name("word/media/image3.png").is_ok(), "the log and each round's drift have a chart");

    let csv = String::from_utf8(report::write(&p, &plan(), Format::Csv).unwrap()).unwrap();
    assert!(csv.contains(&format!("Krippendorff's alpha,{alpha},")) && !csv.contains("words"));
    let json = String::from_utf8(report::write(&p, &plan(), Format::Json).unwrap()).unwrap();
    assert!(json.contains("\"name\": \"Round 2\"") && !json.contains("words"), "the units' words stay out");

    let raw = report::write(&p, &plan(), Format::Pdf).unwrap();
    let pdf = String::from_utf8_lossy(&raw);
    assert!(pdf.starts_with("%PDF-") && ["/StructTreeRoot", "/MarkInfo", "/Lang", "pdfuaid:part"].iter().all(|m| pdf.contains(m)));
    if let Ok(to) = std::env::var("REPORTS_TO") {
        for (f, ending) in [(Format::Docx, "docx"), (Format::Pdf, "pdf"), (Format::Html, "html"), (Format::Csv, "csv"), (Format::Json, "json")] {
            std::fs::write(format!("{to}/report.{ending}"), report::write(&p, &plan(), f).unwrap()).unwrap();
        }
    }
    assert!(report::write(&Project::default(), &plan(), Format::Html).is_err());
}

#[test]
fn a_test_against_a_minimum_is_kept_and_reported() {
    let mut p = project();
    let first = p.rounds.remove(0);
    let mapping = Mapping { settings: Settings { minimum: Some(0.7), ..first.mapping.settings.clone() }, ..first.mapping };
    p.rounds.insert(0, Round::new(first.details, first.source, mapping, BTreeMap::new(), Coefficient::CohenKappa, true).unwrap());
    let back = Project::read(&p.write().unwrap()).unwrap();
    assert_eq!(back, p);
    let html = String::from_utf8(report::write(&back, &plan(), Format::Html).unwrap()).unwrap();
    assert_eq!(html.matches("Above .70</th>").count(), 1, "only the round with a minimum has the column");
    assert!(html.contains("was not shown to be above the minimum of .70 set for the study") && html.contains("Tests are one-sided, at the .05 level."));
    let csv = String::from_utf8(report::write(&back, &plan(), Format::Csv).unwrap()).unwrap();
    assert!(csv.contains("Cohen's kappa: one-sided p for above 0.7,") && csv.contains("Krippendorff's alpha: share of resamples below 0.7,"));
}

/// The names on screen and in reports are kept in two places.
#[test]
fn the_window_uses_the_same_names() {
    let words = include_str!("../../../app/ui/src/words.ts").replace("\\'", "'");
    let every = [
        Coefficient::PercentAgreement, Coefficient::CohenKappa, Coefficient::KappaLinear, Coefficient::KappaQuadratic, Coefficient::ScottPi, Coefficient::FleissKappa, Coefficient::KrippendorffAlpha,
        Coefficient::GwetAc1, Coefficient::GwetAc2Linear, Coefficient::GwetAc2Quadratic, Coefficient::Icc11, Coefficient::Icc21, Coefficient::Icc31, Coefficient::Icc1k, Coefficient::Icc2k, Coefficient::Icc3k,
        Coefficient::AlphaMasi, Coefficient::AlphaJaccard, Coefficient::Pearson, Coefficient::Spearman,
    ];
    for c in every {
        assert!(words.contains(&format!("name: \"{}\"", c.name())) || words.contains(&format!("name: '{}'", c.name())), "{}", c.name());
    }
}

fn passage_check(documents: usize) -> PassageCheck {
    let mut csv = String::from("document,coder,code,start,end,text\n");
    for d in 0..documents {
        csv += &format!("D{d},Ada,praise,0,10,Good staff\nD{d},Ben,praise,{},10,{}\nD{d},Ada,blame,20,26,Queues\nD{d},Ben,{},20,26,Queues\n", d % 3, &"Good staff"[d % 3..], if d % 4 == 0 { "praise" } else { "blame" });
    }
    let table = read("p.csv", csv.as_bytes(), None).unwrap();
    let mut p = suggest_positions(&table).unwrap();
    p.settings = Settings { replications: 200, minimum: Some(0.5), ..Settings::default() };
    PassageCheck::new(Details { name: "Passages".into(), ..Details::default() }, Source::Table { name: "p.csv".into(), table }, p).unwrap()
}

#[test]
fn a_check_of_passages_is_kept_and_reported() {
    let before = project();
    assert!(String::from_utf8(before.write().unwrap()).unwrap().contains("\"format\":1,"), "without one, version 0.1.0 can still read the project");
    let p = Project { passages: vec![passage_check(8)], ..before };
    let bytes = p.write().unwrap();
    let back = Project::read(&bytes).unwrap();
    assert_eq!((back.format, &back.passages, &back.rounds), (2, &p.passages, &p.rounds));
    let html = String::from_utf8(report::write(&back, &plan(), Format::Html).unwrap()).unwrap();
    for part in ["<h2>Passages</h2>", "Agreement on Passages in Passages", "Stretches Where Coders Differed", "Widlöcher, A. (2016)", "Two coders each marked passages in eight documents", "resamples of documents", "Not marked"] {
        assert!(html.contains(part), "{part}");
    }
    for f in [Format::Docx, Format::Pdf] {
        assert!(report::write(&back, &plan(), f).unwrap().len() > 1000);
    }
    for f in [Format::Csv, Format::Json] {
        let s = String::from_utf8(report::write(&back, &plan(), f).unwrap()).unwrap();
        assert!(s.contains("Passages") && !s.contains("Good") && !s.contains("Queues"), "the passages' words stay out");
    }
    // A report can be on passages alone, and one document has no interval.
    let alone = Project { passages: vec![passage_check(1)], ..Project::default() };
    let html = String::from_utf8(report::write(&alone, &plan(), Format::Html).unwrap()).unwrap();
    assert!(html.contains("No confidence interval is given, because one document is too few to resample."));
    let mut broken = p;
    broken.passages[0].report.differences[0].document = 99;
    assert!(Project::read(&broken.write().unwrap()).unwrap_err().contains("\"Passages\" in this project is damaged"));
}

#[test]
fn the_window_uses_the_same_names_for_passages() {
    let words = include_str!("../../../app/ui/src/words.ts");
    for m in Measure::ALL {
        assert!(words.contains(&format!("name: '{}'", m.name())) && words.contains(&format!("symbol: '{}'", m.symbol())), "{}", m.name());
    }
}

#[test]
fn a_round_that_joins_spellings_needs_this_version() {
    let table = read("data.csv", b"ID,A,B\n1,Cost,cost\n2,Time,Time\n3,Cost,Time\n4,Time,Time\n", None).unwrap();
    let mapping = Mapping { any_case: true, settings: Settings { replications: 0, ..Settings::default() }, ..suggest(&table) };
    let source = Source::Table { name: "data.csv".into(), table };
    let round = |m: Mapping| Round::new(Details::default(), source.clone(), m, Default::default(), Coefficient::KrippendorffAlpha, false).unwrap();
    let saved = |m: Mapping| Project { rounds: vec![round(m)], ..Project::default() }.write().unwrap();
    let back = Project::read(&saved(mapping.clone())).unwrap();
    assert_eq!((back.format, back.rounds[0].mapping.any_case, back.rounds[0].report.disagreements.len()), (3, true, 1));
    // Without it, a project is written as before, so version 0.2.0 still opens it.
    let plain = saved(Mapping { any_case: false, ..mapping });
    assert!(!String::from_utf8(plain.clone()).unwrap().contains("any_case"));
    assert_eq!(Project::read(&plain).unwrap().format, 1);
}
