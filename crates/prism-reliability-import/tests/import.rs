use prism_reliability_core::{analyze, Coefficient, Measurement, Rating};
use prism_reliability_import::{categories, coders, read, request, resolutions, resolved, suggest, to_csv, Layout, Mapping, Resolution, Several, Table};

fn csv(s: &str) -> Table {
    read("data.csv", s.as_bytes(), None).unwrap()
}

fn alpha(t: &Table, m: &Mapping) -> f64 {
    let mut m = m.clone();
    m.settings.replications = 0;
    let r = analyze(&request(t, &m).unwrap()).unwrap();
    r.values.iter().find(|v| v.coefficient == Coefficient::KrippendorffAlpha).unwrap().value.unwrap()
}

/// Krippendorff's published example, whose nominal alpha is .743.
const MATRIX: &str = "Unit,Ann,Ben,Cara,Dev\n1,1,1,NA,1\n2,2,2,3,2\n3,3,3,3,3\n4,3,3,3,3\n5,2,2,2,2\n6,1,2,3,4\n7,4,4,4,4\n8,1,1,2,1\n9,2,2,2,2\n10,,5,5,5\n11,,,1,1\n12,,,3,\n";

#[test]
fn a_coder_matrix_reads_with_nothing_to_correct() {
    let t = csv(MATRIX);
    let m = suggest(&t);
    assert_eq!((m.unit, &m.layout, &m.missing), (Some(0), &Layout::Matrix { coders: vec![1, 2, 3, 4] }, &vec!["NA".to_string()]));
    assert!((alpha(&t, &m) - 0.743).abs() < 0.0005);
    assert_eq!(categories(&t, &m).unwrap(), ["1", "2", "3", "4", "5"]);
}

#[test]
fn the_long_layout_gives_the_same_answer() {
    let t = csv(MATRIX);
    let mut long = String::from("unit;coder;code\n");
    for row in &t.rows {
        for j in 1..5 {
            if !row[j].is_empty() {
                long += &format!("{};{};{}\n", row[0], t.columns[j], row[j]);
            }
        }
    }
    let t = csv(&long);
    let m = suggest(&t);
    assert_eq!(m.layout, Layout::Long { coder: 1, rating: 2 });
    assert!((alpha(&t, &m) - 0.743).abs() < 0.0005);
}

#[test]
fn unit_text_is_kept_for_the_disagreement_list() {
    let t = csv("id,excerpt text,A,B\n7,\"She said, \"\"thank you,\"\" and then she left the room.\",praise,none\n8,He asked where the meeting would be held next week.,none,none\n");
    let m = suggest(&t);
    assert_eq!((m.unit, m.text), (Some(0), Some(1)));
    let r = request(&t, &m).unwrap();
    assert_eq!((r.units[0].id.as_str(), r.units[0].text.as_deref()), ("7", Some("She said, \"thank you,\" and then she left the room.")));
    assert_eq!(r.units[0].ratings[0], Some(Rating::Label("praise".into())));
}

#[test]
fn many_different_numbers_are_taken_for_measurements() {
    let rows: String = (0..20).map(|i| format!("{i},{},{}\n", i as f64 * 1.5, i as f64 * 1.5 + 0.5)).collect();
    let t = csv(&format!("case,A,B\n{rows}"));
    assert_eq!(suggest(&t).measurement, Measurement::Interval);
}

#[test]
fn text_files_in_other_encodings_and_shapes_open() {
    let windows = read("a.csv", b"unit,A,B\n1,caf\xe9,the\n", None).unwrap();
    assert_eq!(windows.rows[0][1], "café");
    assert!(windows.notes[0].contains("Windows-1252"));
    let mut utf16 = vec![0xff, 0xfe];
    utf16.extend("unit\tA\tB\n1\tx\ty\n".encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(read("a.txt", &utf16, None).unwrap().columns, ["unit", "A", "B"]);
    assert_eq!(read("a.csv", "\u{feff}unit,A\n1,2\n".as_bytes(), None).unwrap().columns[0], "unit");
    let uneven = csv("unit,A,B\n1,x\n\n2,x,y,z\n");
    assert_eq!((uneven.columns.len(), uneven.rows.len()), (4, 2));
    assert!(uneven.notes[0].starts_with("2 rows"));
}

#[test]
fn a_workbook_reads_the_sheet_asked_for() {
    let book = include_bytes!("two-sheets.xlsx");
    let first = read("b.xlsx", book, None).unwrap();
    assert_eq!((first.sheet.as_deref(), first.sheets.len()), (Some("Round 1"), 2));
    assert_eq!(first.columns, ["Unit", "Ann", "Ben"]);
    // Whole numbers keep no decimal point.
    assert_eq!(first.rows, [["1", "2", "2"], ["2", "3", "3.5"], ["3", "", "1"]]);
    assert_eq!(read("b.xlsx", book, Some("Round 2")).unwrap().rows[0], ["1", "yes", "no"]);
    assert!(read("b.xlsx", book, Some("Round 9")).unwrap_err().contains("no sheet"));
}

#[test]
fn problems_are_explained() {
    assert!(read("a.docx", b"x", None).unwrap_err().contains(".xlsx"));
    assert!(read("a.xls", b"x", None).unwrap_err().contains("older Excel"));
    assert!(read("a.xlsx", b"not a workbook", None).unwrap_err().contains("could not be opened"));
    assert!(read("a.csv", b"PK\0\0", None).unwrap_err().contains("not a text file"));
    assert!(read("a.csv", b"\n\n", None).unwrap_err().contains("nothing"));
    assert!(read("a.csv", b"unit,A,B\n", None).unwrap_err().contains("no rows"));

    let t = csv("unit,coder,code\n1,A,x\n1,B,x\n1,A,y\n");
    assert!(request(&t, &suggest(&t)).unwrap_err().contains("A rated unit 1 more than once"));
    let t = csv(MATRIX);
    let one = Mapping { layout: Layout::Matrix { coders: vec![1] }, ..suggest(&t) };
    assert!(request(&t, &one).unwrap_err().contains("at least two columns"));
    let twice = Mapping { unit: Some(1), ..suggest(&t) };
    assert!(request(&t, &twice).unwrap_err().contains("\"Ann\" is chosen for two things"));
    let gone = Mapping { unit: Some(40), ..suggest(&t) };
    assert!(request(&t, &gone).unwrap_err().contains("not in this file"));
}

#[test]
fn agreed_codes_are_saved_beside_the_originals_and_open_again() {
    let t = csv("ID,Note,Ann,Ben\n1,\"a, b\",x,x\n2,,x,y\n3,é,NA,y\n4,,y,x\n");
    let mut m = suggest(&t);
    m.text = None;
    m.layout = Layout::Matrix { coders: vec![2, 3] };
    let decided = [(1, Resolution { code: "y".into(), reason: "It names \"y\", twice".into() })].into();
    let saved = to_csv(&resolved(Some((&t, &m)), &request(&t, &m).unwrap(), &decided).unwrap()).unwrap();

    let again = read("resolved.csv", &saved, None).unwrap();
    assert_eq!(again.columns, ["ID", "Note", "Ann", "Ben", "Agreed code", "Reason for agreed code"]);
    // Agreement is its own code, a decision is kept with its reason, and the rest stays open.
    assert_eq!(again.rows[0], ["1", "a, b", "x", "x", "x", ""]);
    assert_eq!(again.rows[1], ["2", "", "x", "y", "y", "It names \"y\", twice"]);
    assert_eq!(again.rows[2], ["3", "é", "NA", "y", "", ""]);
    assert_eq!(again.rows[3][4], "");

    let mut m = suggest(&again);
    assert_eq!((m.agreed, m.reason), (Some(4), Some(5)));
    assert!(matches!(&m.layout, Layout::Matrix { coders } if !coders.contains(&4) && !coders.contains(&5)));
    m.layout = Layout::Matrix { coders: vec![2, 3] };
    assert_eq!(resolutions(&again, &m)[1].code, "y");
    // A second round keeps the first one's decision, and an emptied decision is emptied.
    let q = request(&again, &m).unwrap();
    let second = resolved(Some((&again, &m)), &q, &[(3, Resolution { code: "x".into(), reason: String::new() })].into()).unwrap();
    assert_eq!((second.columns.len(), second.rows[1][4].as_str(), second.rows[3][4].as_str()), (6, "y", "x"));
    let emptied = resolved(Some((&again, &m)), &q, &[(1, Resolution::default())].into()).unwrap();
    assert_eq!(emptied.rows[1][4], "");
}

#[test]
fn agreed_codes_for_the_long_layout_are_saved_one_row_per_unit() {
    let t = csv("unit,coder,code\n1,Ann,x\n1,Ben,y\n2,Ann,x\n2,Ben,x\n3,Ben,x\n");
    let m = suggest(&t);
    let out = resolved(Some((&t, &m)), &request(&t, &m).unwrap(), &[(0, Resolution { code: "y".into(), reason: "why".into() })].into()).unwrap();
    assert_eq!(out.columns, ["Unit", "Ann", "Ben", "Agreed code", "Reason for agreed code"]);
    assert_eq!(out.rows, [["1", "x", "y", "y", "why"], ["2", "x", "x", "x", ""], ["3", "", "x", "", ""]]);
}

/// Made by PrismQDA itself, with the results of its own agreement run on Ada and Ben. The third coder is a model.
fn exported(name: &str) -> Table {
    let path = format!("{}/tests/prismqda/{name}", env!("CARGO_MANIFEST_DIR"));
    read(name, &std::fs::read(path).unwrap(), None).unwrap()
}

fn same_as_prismqda(t: &Table, m: &Mapping, theirs: &serde_json::Value) {
    let mut m = m.clone();
    m.settings.replications = 0;
    let r = analyze(&request(t, &m).unwrap()).unwrap();
    for (c, name) in [(Coefficient::PercentAgreement, "percent_agreement"), (Coefficient::CohenKappa, "cohen_kappa"), (Coefficient::ScottPi, "scott_pi"), (Coefficient::GwetAc1, "gwet_ac1"), (Coefficient::KrippendorffAlpha, "krippendorff_alpha")] {
        let (x, y) = (r.values.iter().find(|v| v.coefficient == c).unwrap().value.unwrap(), theirs[name].as_f64().unwrap());
        assert!((x - y).abs() < 1e-12, "{name}: {x}, PrismQDA gives {y}");
    }
    assert_eq!(r.units_compared as u64, theirs["units_compared"].as_u64().unwrap());
}

#[test]
fn coding_from_prismqda_gives_prismqdas_own_results() {
    let theirs: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{}/tests/prismqda/prismqda-results.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    for ending in ["csv", "xlsx"] {
        let t = exported(&format!("prismqda-single.{ending}"));
        let m = suggest(&t);
        assert_eq!((&m.layout, &m.several, &m.leave_out), (&Layout::PrismQda { overlapping: false }, &None, &vec!["Model A".to_string()]));
        assert_eq!(coders(&t, &m).len(), 3);
        assert!(t.notes.iter().any(|n| n.contains("AI model")));
        same_as_prismqda(&t, &m, &theirs["single"]["overall"]);

        let t = exported(&format!("prismqda-several.{ending}"));
        let mut m = suggest(&t);
        assert_eq!(m.several, Some(Several::default()));
        for code in theirs["several"]["by_code"].as_array().unwrap() {
            m.several = Some(Several { code: Some(code["name"].as_str().unwrap().into()), ..Several::default() });
            same_as_prismqda(&t, &m, &code["detail"]["agreement"]);
        }
    }
}

const HEAD: &str = "Source,Folder,Unit ID,Speaker,Code,Coder,Coder type,Layer,How it was coded,Text,Start,End,Rationale,Coded on,Case\n";

#[test]
fn passages_cut_differently_match_as_the_user_chooses() {
    let t = csv(&format!(
        "{HEAD}Doc,,,,Cost,Ada,human,coder,human,The fees are high,0,17,,,\nDoc,,,,Cost,Ben,human,coder,human,fees are high,4,17,,,\nDoc,,,,Help,Ada,human,coder,human,Staff were kind,20,35,,,\nDoc,,,,Cost,Ben,human,coder,human,Staff were kind,20,35,,,\nDoc,,,,Cost,Ada,human,final,human,Staff were kind,20,35,,,\nPhoto,,,,Cost,Ada,human,coder,human,[Area of a picture] left,,,,,\n"
    ));
    let mut m = suggest(&t);
    assert_eq!(m.layout, Layout::PrismQda { overlapping: false });
    for said in ["2 passages overlap", "1 coded area", "1 code from the final layer"] {
        assert!(t.notes.iter().any(|n| n.starts_with(said)), "{said}: {:?}", t.notes);
    }
    assert_eq!(request(&t, &m).unwrap().units.len(), 3);
    m.layout = Layout::PrismQda { overlapping: true };
    let r = request(&t, &m).unwrap();
    assert_eq!((r.units.len(), r.units[0].id.as_str(), r.units[0].text.as_deref()), (2, "Doc, characters 1 to 17", Some("The fees are high")));
    // Passages that only touch stay apart, and a named unit holds its parts whatever they cover.
    let t = csv(&format!("{HEAD}Doc,,,,A,Ada,human,coder,human,ab,0,2,,,\nDoc,,,,A,Ben,human,coder,human,cd,2,4,,,\nDoc,,u7,,A,Ada,human,coder,human,ef,5,7,,,\nDoc,,u7,,A,Ada,human,coder,human,gh,8,10,,,\nDoc,,u7,,B,Ben,human,coder,human,ef gh,5,10,,,\n"));
    let r = request(&t, &Mapping { layout: Layout::PrismQda { overlapping: true }, ..suggest(&t) }).unwrap();
    assert_eq!(r.units.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(), ["Doc, characters 1 to 2", "Doc, characters 3 to 4", "Doc: u7"]);
}

#[test]
fn several_codes_in_a_cell_or_on_rows_of_their_own() {
    let wide = csv("unit,Ann,Ben\n1,Cost; Access,Access;Cost\n2,Cost,Cost; Help\n3,Help,\n");
    let m = suggest(&wide);
    assert_eq!(m.several, Some(Several { separator: ";".into(), code: None }));
    assert_eq!(categories(&wide, &m).unwrap(), ["Access", "Cost", "Help"]);
    let long = csv("unit,coder,code\n1,Ann,Cost\n1,Ann,Access\n1,Ben,Access\n1,Ben,Cost\n2,Ann,Cost\n2,Ben,Cost\n2,Ben,Help\n3,Ann,Help\n");
    let mut l = suggest(&long);
    assert!(request(&long, &l).unwrap_err().contains("several codes"));
    l.several = Some(Several::default());
    let value = |t, m: &Mapping| analyze(&request(t, m).unwrap()).unwrap().values[1].value.unwrap();
    assert_eq!(value(&wide, &m), value(&long, &l));
    l.leave_out = vec!["Ben".into()];
    assert_eq!(request(&long, &l).unwrap().coders, ["Ann"]);

    // Agreed sets are saved beside the originals and open again as sets.
    l.leave_out.clear();
    let r = request(&long, &l).unwrap();
    let out = resolved(Some((&long, &l)), &r, &[(1, Resolution { code: "Cost; Help".into(), reason: "Both".into() })].into()).unwrap();
    let again = read("a.csv", &to_csv(&out).unwrap(), None).unwrap();
    assert_eq!(again.rows[0], ["1", "Access; Cost", "Access; Cost", "Access; Cost", ""]);
    assert_eq!((suggest(&again).several, resolutions(&again, &suggest(&again))[1].code.as_str()), (m.several, "Cost; Help"));
}

#[test]
fn a_column_named_text_is_never_taken_for_a_coder() {
    let t = read("t.csv", b"unit,text,Ada,Ben\n1,Fine,a,b\n2,Good,a,a\n", None).unwrap();
    let m = suggest(&t);
    assert_eq!((m.text, m.layout), (Some(1), Layout::Matrix { coders: vec![2, 3] }));
}

#[test]
fn passages_are_read_with_their_places() {
    use prism_reliability_core::passages::analyze as compare;
    use prism_reliability_import::{documents, passage_coders, passage_request, suggest_positions, Columns};
    let t = csv("Transcript,Coder,Code,Start,End,Text,Document length\nA,Ann,Cost,0,4,Fees,20\nA,Ben,Cost,0,4,Fees,20\nA,Ann,Help,10,15,staff,20\nB,Ann,Cost,2,8,,\nB,Ben,,,,,\nC,Ann,Cost,1,3,,\n");
    let mut p = suggest_positions(&t).unwrap();
    assert_eq!(p.columns, Columns::Chosen { document: Some(0), coder: Some(1), code: Some(2), start: Some(3), end: Some(4), text: Some(5), length: Some(6) });
    assert_eq!(passage_coders(&t, &p), ["Ann", "Ben"]);
    assert_eq!(documents(&t, &p).unwrap(), [("A".into(), 15.0, Some(20.0)), ("B".into(), 8.0, None), ("C".into(), 3.0, None)]);
    // Ben marked nothing in B and says so. Nothing says whether Ben read C.
    assert_eq!(compare(&passage_request(&t, &p).unwrap()).unwrap().compared, 2);
    p.all_coded = true;
    p.lengths.insert("B".into(), 30.0);
    p.end_included = true;
    let r = passage_request(&t, &p).unwrap();
    assert_eq!((compare(&r).unwrap().compared, r.documents[1].length, r.documents[0].passages[0].end), (3, Some(30.0), 5.0));
    let wrong = |s: &str| {
        let t = csv(s);
        passage_request(&t, &suggest_positions(&t).unwrap()).unwrap_err()
    };
    assert!(wrong("coder,code,start,end\nAnn,x,1,two\n").contains("Data row 1 has no number for the end: \"two\""));
    assert!(wrong("coder,code,start,end\nAnn,,1,2\n").contains("Data row 1 has no code"));
    assert!(suggest_positions(&csv("unit,Ann,Ben\n1,a,b\n")).is_none());
}

#[test]
fn prismqda_passages_keep_their_places() {
    use prism_reliability_core::passages::{analyze as compare, words};
    use prism_reliability_import::{passage_request, suggest_positions};
    let t = csv(&format!(
        "{HEAD}Doc,One,,,Cost,Ada,human,coder,human,The fees are high,0,17,,,\nDoc,One,,,Cost,Ben,human,coder,human,fees are high,4,17,,,\nDoc,Two,,,Cost,Ada,human,coder,human,Late,3,7,,,\nDoc,One,,,Cost,Ada,human,final,human,The fees are high,0,17,,,\nDoc,One,,,Cost,M,model,coder,ai,The,0,3,,,\n"
    ));
    let r = passage_request(&t, &suggest_positions(&t).unwrap()).unwrap();
    assert_eq!((r.coders.len(), r.documents[0].id.as_str(), r.documents[1].id.as_str()), (2, "One/Doc", "Two/Doc"));
    let x = compare(&r).unwrap();
    let d = &x.differences[0];
    assert_eq!((x.differences.len(), d.start, d.end, words(&r.documents[0], d.start, d.end).as_deref()), (1, 0.0, 4.0, Some("The ")));
}

#[test]
fn codes_that_look_alike_can_be_joined() {
    let t = csv("ID,A,B\n1,Cost,cost\n2,Cost,Cost\n3,Time,time \n4,Extra  help,extra help\n5,Extra help,Time\n");
    let apart = suggest(&t);
    assert_eq!(categories(&t, &apart).unwrap().len(), 7);
    let one = Mapping { any_case: true, categories: Some(vec!["cost".into(), "Cost".into(), "Unused".into(), "Time".into(), "extra help".into()]), ..apart.clone() };
    let r = request(&t, &one).unwrap();
    assert_eq!(categories(&t, &one).unwrap(), ["Cost", "Extra help", "Time"].map(String::from).map(|c| if c == "Extra help" { "Extra  help".into() } else { c }));
    assert_eq!(r.categories.unwrap(), ["Cost", "Unused", "Time", "Extra  help"]);
    assert!(alpha(&t, &one) > alpha(&t, &apart));
    // Two spellings on one unit are one code, and the code picked to compare follows the spelling that stands for it.
    let t = csv("ID,A,B\n1,Cost; cost,Cost\n2,Time,Time; Cost\n");
    let m = Mapping { any_case: true, several: Some(Several { separator: ";".into(), code: Some("cost".into()) }), ..suggest(&t) };
    let r = request(&t, &m).unwrap();
    assert_eq!((r.units[0].ratings[0].clone(), r.code.as_deref()), (Some(Rating::Set(vec!["Cost".into()])), Some("Cost")));
}
