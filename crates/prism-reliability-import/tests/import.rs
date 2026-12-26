use prism_reliability_core::{analyze, Coefficient, Measurement, Rating};
use prism_reliability_import::{categories, read, request, resolutions, resolved, suggest, to_csv, Layout, Mapping, Resolution, Table};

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
