//! A report as a Word document: real heading styles, APA tables with a marked header row, and charts with alternative
//! text. The approach is that of PrismQDA's own Word writer.

use std::io::{Cursor, Write};

use crate::chart::escape;
use crate::pdf::{png, widths};
use crate::report::{Block, Document};

/// The page inside its margins, in twentieths of a point, and in the units Office measures pictures in.
const WIDE: usize = 9360;
const PICTURE: f64 = 5_943_600.0;

fn run(text: &str, look: &str) -> String {
    let look = if look.is_empty() { String::new() } else { format!("<w:rPr>{look}</w:rPr>") };
    let lines: Vec<String> = text.lines().map(|l| format!("<w:t xml:space=\"preserve\">{}</w:t>", escape(l))).collect();
    format!("<w:r>{look}{}</w:r>", lines.join("<w:br/>"))
}

fn paragraph(style: &str, runs: &str) -> String {
    let style = if style.is_empty() { String::new() } else { format!("<w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>") };
    format!("<w:p>{style}{runs}</w:p>")
}

fn caption(what: &str, number: usize, title: &str) -> String {
    paragraph("CaptionNumber", &run(&format!("{what} {number}"), "<w:b/>")) + &paragraph("CaptionTitle", &run(title, "<w:i/>"))
}

/// Rules above and below the header and below the last row, and no others.
fn table(header: &[String], rows: &[Vec<String>], note: bool) -> String {
    let longest = widths(header, rows);
    let all: f64 = longest.iter().sum();
    let widths: Vec<usize> = longest.iter().map(|l| (l / all * WIDE as f64) as usize).collect();
    // A short table stays on one page with its title.
    let style = if rows.len() <= 25 { "TableKept" } else { "TableText" };
    // Many columns need smaller words to stay whole.
    let small = if header.len() > 7 { "<w:sz w:val=\"16\"/>" } else { "" };
    let line = |cells: &[String], first: bool, last: bool| -> String {
        let rule = |side: &str, size: u8| format!("<w:{side} w:val=\"single\" w:sz=\"{size}\" w:space=\"0\" w:color=\"000000\"/>");
        let mut rules = String::new();
        if first {
            rules += &rule("top", 8);
        }
        if first || last {
            rules += &rule("bottom", if last { 8 } else { 4 });
        }
        let rules = if rules.is_empty() { rules } else { format!("<w:tcBorders>{rules}</w:tcBorders>") };
        let cells: String = cells.iter().zip(&widths).map(|(c, w)| format!("<w:tc><w:tcPr><w:tcW w:w=\"{w}\" w:type=\"dxa\"/>{rules}</w:tcPr>{}</w:tc>", paragraph(if last && !note { "TableText" } else { style }, &run(c, small)))).collect();
        format!("<w:tr><w:trPr><w:cantSplit/>{}</w:trPr>{cells}</w:tr>", if first { "<w:tblHeader/>" } else { "" })
    };
    let grid: String = widths.iter().map(|w| format!("<w:gridCol w:w=\"{w}\"/>")).collect();
    let body: String = rows.iter().enumerate().map(|(i, r)| line(r, false, i + 1 == rows.len())).collect();
    format!("<w:tbl><w:tblPr><w:tblW w:w=\"{WIDE}\" w:type=\"dxa\"/><w:tblLayout w:type=\"fixed\"/><w:tblLook w:val=\"04A0\" w:firstRow=\"1\" w:lastRow=\"0\" w:firstColumn=\"1\" w:lastColumn=\"0\" w:noHBand=\"1\" w:noVBand=\"1\"/></w:tblPr><w:tblGrid>{grid}</w:tblGrid>{}{body}</w:tbl>", line(header, true, rows.is_empty()))
}

fn picture(n: usize, alt: &str, width: f64, height: f64) -> String {
    let (cx, cy, alt) = (PICTURE as i64, (PICTURE * height / width) as i64, escape(alt));
    let inner = format!(
        "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{n}\" name=\"Figure {n}\" descr=\"{alt}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{n}\" name=\"Figure {n}\" descr=\"{alt}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"rIdM{n}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
    );
    paragraph("", &inner)
}

fn style(id: &str, name: &str, paragraph: &str, run: &str) -> String {
    format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:basedOn w:val=\"Normal\"/><w:qFormat/><w:pPr>{paragraph}</w:pPr><w:rPr>{run}</w:rPr></w:style>")
}

fn styles() -> String {
    let heading = |n: u8, before: u16, size: u8| style(&format!("Heading{n}"), &format!("heading {n}"), &format!("<w:keepNext/><w:spacing w:before=\"{before}\" w:after=\"100\"/><w:outlineLvl w:val=\"{}\"/>", n - 1), &format!("<w:b/><w:sz w:val=\"{size}\"/>"));
    [
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:eastAsia=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/><w:lang w:val=\"en-US\" w:eastAsia=\"en-US\" w:bidi=\"ar-SA\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>".to_string(),
        heading(1, 0, 34),
        heading(2, 360, 28),
        heading(3, 240, 24),
        style("Aside", "Aside", "<w:spacing w:after=\"120\"/>", "<w:color w:val=\"555555\"/><w:sz w:val=\"19\"/>"),
        style("Caution", "Caution", "<w:pBdr><w:left w:val=\"single\" w:sz=\"18\" w:space=\"8\" w:color=\"B45309\"/></w:pBdr><w:ind w:left=\"200\"/>", ""),
        style("CaptionNumber", "Caption Number", "<w:keepNext/><w:spacing w:before=\"240\" w:after=\"0\"/>", ""),
        style("CaptionTitle", "Caption Title", "<w:keepNext/><w:spacing w:after=\"80\"/>", ""),
        style("TableText", "Table Text", "<w:spacing w:before=\"30\" w:after=\"30\" w:line=\"240\" w:lineRule=\"auto\"/>", "<w:sz w:val=\"19\"/>"),
        style("TableKept", "Table Text Kept", "<w:keepNext/><w:spacing w:before=\"30\" w:after=\"30\" w:line=\"240\" w:lineRule=\"auto\"/>", "<w:sz w:val=\"19\"/>"),
        style("TableNote", "Table Note", "<w:spacing w:before=\"60\" w:after=\"200\"/>", "<w:sz w:val=\"20\"/>"),
        style("Reference", "Reference", "<w:ind w:left=\"720\" w:hanging=\"720\"/>", ""),
        "<w:style w:type=\"table\" w:default=\"1\" w:styleId=\"TableNormal\"><w:name w:val=\"Normal Table\"/><w:uiPriority w:val=\"99\"/><w:semiHidden/><w:tblPr><w:tblInd w:w=\"0\" w:type=\"dxa\"/><w:tblCellMar><w:top w:w=\"0\" w:type=\"dxa\"/><w:left w:w=\"80\" w:type=\"dxa\"/><w:bottom w:w=\"0\" w:type=\"dxa\"/><w:right w:w=\"80\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr></w:style></w:styles>".to_string(),
    ]
    .concat()
}

pub(crate) fn write(d: &Document) -> Result<Vec<u8>, String> {
    let mut pictures: Vec<Vec<u8>> = Vec::new();
    let mut body = paragraph("Heading1", &run(&d.title, "")) + &paragraph("Aside", &run(&d.subtitle, ""));
    for b in &d.blocks {
        body += &match b {
            Block::Heading { level, text } => paragraph(&format!("Heading{level}"), &run(text, "")),
            Block::Paragraph { text } => paragraph("", &run(text, "")),
            Block::Aside { text } => paragraph("Aside", &run(text, "")),
            Block::Caution { text } => paragraph("Caution", &run(text, "")),
            Block::Reference { text } => paragraph("Reference", &run(text, "")),
            Block::Table { number, title, header, rows, note } => {
                let note = if note.is_empty() { String::new() } else { run("Note.", "<w:i/>") + &run(&format!(" {note}"), "") };
                caption("Table", *number, title) + &table(header, rows, !note.is_empty()) + &paragraph("TableNote", &note)
            }
            Block::Figure { number, title, alt, svg } => {
                let (bytes, width, height) = png(svg, 3.0).ok_or("The chart could not be drawn.")?;
                pictures.push(bytes);
                caption("Figure", *number, title) + &picture(pictures.len(), alt, width, height)
            }
        };
    }
    const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
    const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
    const WORD: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
    let document = format!("{HEAD}<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"{OFFICE}\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>{body}<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>");
    let types = format!("{HEAD}<Types xmlns=\"{PACKAGE}/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/><Override PartName=\"/word/document.xml\" ContentType=\"{WORD}.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"{WORD}.styles+xml\"/><Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/></Types>");
    let root = format!("{HEAD}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{OFFICE}/officeDocument\" Target=\"word/document.xml\"/><Relationship Id=\"rId2\" Type=\"{PACKAGE}/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/></Relationships>");
    let links: String = (1..=pictures.len()).map(|n| format!("<Relationship Id=\"rIdM{n}\" Type=\"{OFFICE}/image\" Target=\"media/image{n}.png\"/>")).collect();
    let links = format!("{HEAD}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{OFFICE}/styles\" Target=\"styles.xml\"/>{links}</Relationships>");
    let core = format!("{HEAD}<cp:coreProperties xmlns:cp=\"{PACKAGE}/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>Prism Reliability</dc:creator><dc:language>en-US</dc:language></cp:coreProperties>", escape(&d.title));

    let mut files: Vec<(String, Vec<u8>)> = [("[Content_Types].xml", types), ("_rels/.rels", root), ("word/document.xml", document), ("word/_rels/document.xml.rels", links), ("word/styles.xml", styles()), ("docProps/core.xml", core)].into_iter().map(|(n, s)| (n.into(), s.into_bytes())).collect();
    files.extend(pictures.into_iter().enumerate().map(|(i, p)| (format!("word/media/image{}.png", i + 1), p)));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}
