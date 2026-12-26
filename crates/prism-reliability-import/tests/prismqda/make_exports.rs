// Makes the files in this folder. Run it as a test of prismqda-export in the PrismQDA repository (made at commit 2f55682),
// with OUT set to the folder to write to.
use prismqda_engine::*;
use prismqda_export::{export_segments, Format};
use serde_json::json;
#[test]
fn make() {
    let out = std::env::var("OUT").unwrap();
    let dir = tempfile::TempDir::new().unwrap();
    let mut o = OpenOptions::new("tester"); o.backup_on_open = false;
    let mut p = Project::create(dir.path().join("r.pqda"), &NewProject::new("Reliability"), &o).unwrap();
    let mut seed = 7u64; let mut roll = move |n: u64| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) % n };
    let comments = ["The fees are too high for me.", "My advisor answered every email.", "I could not find the office.", "The library was open late, which helped.", "Parking cost more than lunch."];
    let codes: Vec<i64> = ["Cost", "Support", "Access"].iter().map(|c| p.add_code(&NewCode::new(*c)).unwrap()).collect();
    let ada = p.add_coder(&NewCoder::human("Ada")).unwrap(); let ben = p.add_coder(&NewCoder::human("Ben")).unwrap();
    let model = p.add_coder(&NewCoder { name: "Model A".into(), role: CoderRole::Model, local_id: None, provider: Some("test".into()), model_name: Some("Model A".into()), model_version: None }).unwrap();
    let mut runs = serde_json::Map::new();
    for (doc, several) in [("Comments, week 1", true), ("Comments, week 2", false)] {
        let mut text = String::new(); let mut spans = vec![];
        for i in 0..40 { let start = text.chars().count() as i64; text.push_str(comments[i % 5]); spans.push((start, text.chars().count() as i64)); text.push('\n'); }
        let source = p.add_source(&NewSource::new(doc, SourceType::Document, text)).unwrap();
        let mut units = vec![];
        for (i, (a, b)) in spans.iter().enumerate() {
            let u = p.add_unit(source, UnitKind::Paragraph, *a, *b, Some(&format!("C{:02}", i + 1))).unwrap(); units.push(u);
            let truth = roll(3) as usize;
            for coder in [ada, ben, model] {
                if roll(12) == 0 { continue; }
                let mut mine = vec![if roll(4) == 0 { roll(3) as usize } else { truth }];
                if several && roll(4) == 0 { mine.push((mine[0] + 1) % 3); }
                for c in mine { let mut n = NewCoding::new(source, *a, *b, codes[c], coder); n.unit_id = Some(u); p.apply_coding(&n).unwrap(); }
            }
        }
        let f: SegmentFilter = serde_json::from_value(json!({"source_ids": [source]})).unwrap();
        let name = if several { "several" } else { "single" };
        for (ext, fmt) in [("csv", Format::Csv), ("xlsx", Format::Xlsx)] { std::fs::write(format!("{out}/prismqda-{name}.{ext}"), export_segments(&p, fmt, &f).unwrap()).unwrap(); }
        let run = p.agreement_run(&serde_json::from_value(json!({"coder_ids": [ada, ben], "unit_ids": units, "mode": if several {"per_code"} else {"single_label"}, "bootstrap_replications": 1000})).unwrap()).unwrap();
        runs.insert(name.into(), json!({"overall": run.overall, "by_code": run.by_code}));
    }
    std::fs::write(format!("{out}/prismqda-results.json"), serde_json::to_string_pretty(&runs).unwrap()).unwrap();
}
