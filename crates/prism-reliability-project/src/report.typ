// The layout of a PDF report. The content comes from data.json, written by pdf.rs, so nothing a user typed is ever read
// as Typst markup. Exported as PDF/UA-1: headings, paragraphs and tables with header rows are tagged.

#let data = json("data.json")

#set document(title: data.title, author: "Prism Reliability")
#set text(font: data.fonts, size: 11pt, lang: "en")
#set page(paper: "us-letter", margin: 1in, numbering: "1")
#set par(justify: false)
#show heading.where(level: 1): set text(size: 17pt)
#show heading.where(level: 2): it => { v(10pt); set text(size: 13pt); it }
#show heading.where(level: 3): set text(size: 11pt)

#let small(t) = text(size: 9.5pt, fill: rgb("#555555"), t)

// A short table stays on one page with its title, as APA asks.
#let apa-table(t) = block(breakable: t.rows.len() > 25, width: 100%, above: 16pt, below: 16pt)[
  #strong[Table #t.number] \
  #emph(t.title)
  #set text(size: if t.header.len() > 7 { 8pt } else { 9.5pt })
  #table(
    columns: t.columns.map(c => c * 1fr),
    stroke: none,
    inset: (x: 4pt, y: 3pt),
    align: left,
    table.hline(stroke: 1pt),
    table.header(..t.header),
    table.hline(stroke: 0.5pt),
    ..t.rows.flatten(),
    table.hline(stroke: 1pt),
  )
  #if t.note != "" { text(size: 9.5pt)[#emph[Note.] #t.note] }
]

#let apa-figure(f) = block(breakable: false, width: 100%, above: 16pt, below: 16pt)[
  #strong[Figure #f.number] \
  #emph(f.title)
  #v(4pt)
  #image(bytes(f.svg), format: "svg", alt: f.alt, width: 100%)
]

= #data.title
#small(data.subtitle)

#for b in data.blocks {
  if b.kind == "heading" { heading(level: b.level, b.text) }
  else if b.kind == "paragraph" { par(b.text) }
  else if b.kind == "aside" { par(small(b.text)) }
  else if b.kind == "caution" { block(stroke: (left: 2pt + rgb("#B45309")), inset: (left: 8pt, y: 4pt), width: 100%, b.text) }
  else if b.kind == "table" { apa-table(b) }
  else if b.kind == "figure" { apa-figure(b) }
  else if b.kind == "reference" { par(hanging-indent: 0.5in, b.text) }
}
