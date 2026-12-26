//! A report as one web page that needs nothing else: headings in order, tables with captions and header cells, and
//! charts with text alternatives.

use std::fmt::Write;

use crate::chart::escape;
use crate::report::{Block, Document};

const STYLE: &str = "body{margin:0 auto;max-width:52rem;padding:2rem 1.25rem 4rem;font:1rem/1.6 system-ui,'Segoe UI',Arial,sans-serif;color:#151a3d;background:#fff}h1{font-size:1.7rem;line-height:1.25;margin:0 0 .25rem}h2{font-size:1.3rem;margin:2.25rem 0 .5rem}h3{font-size:1.05rem;margin:1.5rem 0 .5rem}p{margin:.6rem 0}.aside{color:#565c80;font-size:.9rem}.caution{border-left:3px solid #b45309;padding:.3rem .8rem}.wide{overflow-x:auto;margin:1.25rem 0}table{border-collapse:collapse;border-top:2px solid #151a3d;border-bottom:2px solid #151a3d;font-size:.92rem}caption{text-align:left;padding-bottom:.4rem}caption b,figcaption b{display:block}th,td{padding:.35rem .75rem;text-align:left;vertical-align:top}thead th{border-bottom:1px solid #151a3d;vertical-align:bottom}tbody th{font-weight:400}.note{font-size:.88rem;margin-top:.4rem}figure{margin:1.25rem 0}figure svg{max-width:100%;height:auto;margin-top:.5rem}.reference{padding-left:2rem;text-indent:-2rem}@media print{body{max-width:none;padding:0}.wide{overflow:visible}}";

pub(crate) fn write(d: &Document) -> String {
    let mut s = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{0}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<main>\n<h1>{0}</h1>\n<p class=\"aside\">{1}</p>\n",
        escape(&d.title),
        escape(&d.subtitle)
    );
    for b in &d.blocks {
        let _ = match b {
            Block::Heading { level, text } => writeln!(s, "<h{level}>{}</h{level}>", escape(text)),
            Block::Paragraph { text } => writeln!(s, "<p>{}</p>", escape(text)),
            Block::Aside { text } => writeln!(s, "<p class=\"aside\">{}</p>", escape(text)),
            Block::Caution { text } => writeln!(s, "<p class=\"caution\">{}</p>", escape(text)),
            Block::Reference { text } => writeln!(s, "<p class=\"reference\">{}</p>", escape(text)),
            Block::Figure { number, title, alt: _, svg } => writeln!(s, "<figure><figcaption><b>Figure {number}</b><i>{}</i></figcaption>{svg}</figure>", escape(title)),
            Block::Table { number, title, header, rows, note } => {
                let head: String = header.iter().map(|h| format!("<th scope=\"col\">{}</th>", escape(h))).collect();
                let cell = |(j, c): (usize, &String)| if j == 0 { format!("<th scope=\"row\">{}</th>", escape(c)) } else { format!("<td>{}</td>", escape(c)) };
                let body: String = rows.iter().map(|r| format!("<tr>{}</tr>\n", r.iter().enumerate().map(cell).collect::<String>())).collect();
                let note = if note.is_empty() { String::new() } else { format!("<p class=\"note\"><i>Note.</i> {}</p>", escape(note)) };
                // A wide table scrolls inside its own box, which the keyboard can reach.
                writeln!(s, "<div class=\"wide\" tabindex=\"0\" role=\"group\" aria-label=\"Table {number}\"><table><caption><b>Table {number}</b><i>{}</i></caption>\n<thead><tr>{head}</tr></thead>\n<tbody>\n{body}</tbody></table>{note}</div>", escape(title))
            }
        };
    }
    s.push_str("</main>\n</body>\n</html>\n");
    s
}
