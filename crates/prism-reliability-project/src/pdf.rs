//! A report as a tagged PDF. Typst lays it out and writes PDF/UA-1, and refuses to write a file that fails its checks.
//! The approach is that of PrismStatistics: a fixed template, and content that reaches it only as data.

use std::sync::{Arc, LazyLock};

use resvg::{tiny_skia, usvg};
use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Smart};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};

use crate::report::{Block, Document};

const TEMPLATE: &str = include_str!("report.typ");
const FONT: &str = "Libertinus Serif";

/// This computer's own fonts, with Typst's behind them.
static SYSTEM: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    typst_assets::fonts().for_each(|f| db.load_font_data(f.to_vec()));
    if db.faces().all(|f| f.families.iter().all(|(n, _)| n != "Arial")) {
        db.set_sans_serif_family(FONT);
    }
    Arc::new(db)
});

struct Fonts {
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
}

/// The fonts that come with Typst, so a report looks the same on every computer.
static BUNDLED: LazyLock<Fonts> = LazyLock::new(|| with(typst_assets::fonts().map(Bytes::new)));

/// Common Windows and macOS fonts for the scripts and symbols Typst's own fonts lack. Read only when a report needs them.
const WIDER: [&str; 14] = ["Segoe UI", "Segoe UI Symbol", "Segoe UI Emoji", "Microsoft YaHei", "Yu Gothic", "Malgun Gothic", "Nirmala UI", "Leelawadee UI", "Ebrima", "Arial Unicode MS", "Apple Symbols", "PingFang SC", "Hiragino Sans", "Apple SD Gothic Neo"];
static WITH_SYSTEM: LazyLock<Fonts> = LazyLock::new(|| {
    let mut files = Vec::new();
    for face in SYSTEM.faces().filter(|f| f.families.iter().any(|(n, _)| WIDER.contains(&n.as_str()))) {
        if let usvg::fontdb::Source::File(path) | usvg::fontdb::Source::SharedFile(path, _) = &face.source {
            if !files.contains(path) {
                files.push(path.clone());
            }
        }
    }
    with(typst_assets::fonts().map(Bytes::new).chain(files.into_iter().filter_map(|f| std::fs::read(f).ok()).map(Bytes::new)))
});

fn with(files: impl Iterator<Item = Bytes>) -> Fonts {
    let fonts: Vec<Font> = files.flat_map(Font::iter).collect();
    Fonts { book: LazyHash::new(FontBook::from_fonts(&fonts)), fonts }
}

static LIBRARY: LazyLock<LazyHash<Library>> = LazyLock::new(|| LazyHash::new(Library::default()));

/// All that Typst may see: the template, the data and the fonts. No files, no packages and no network.
struct Report {
    main: Source,
    data_id: FileId,
    data: Bytes,
    fonts: &'static Fonts,
}

fn file(name: &str) -> FileId {
    FileId::new(RootedPath::new(VirtualRoot::Project, VirtualPath::new(name).expect("a plain file name")))
}

impl World for Report {
    fn library(&self) -> &LazyHash<Library> {
        &LIBRARY
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.fonts.book
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() { Ok(self.main.clone()) } else { Err(FileError::AccessDenied) }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        if id == self.data_id { Ok(self.data.clone()) } else { Err(FileError::AccessDenied) }
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.fonts.get(index).cloned()
    }
    fn today(&self, _offset: Option<typst::foundations::Duration>) -> Option<Datetime> {
        None
    }
}

/// How wide each column should be against the others, from its longest entry, so a column of text gets more room.
pub(crate) fn widths(header: &[String], rows: &[Vec<String>]) -> Vec<f64> {
    (0..header.len()).map(|j| (rows.iter().map(|r| r[j].chars().count()).chain([header[j].chars().count()]).max().unwrap_or(1) as f64).clamp(9.0, 40.0).sqrt()).collect()
}

fn compile(d: &Document, fonts: &'static Fonts, families: &[&str]) -> Result<Vec<u8>, String> {
    let mut data = serde_json::to_value(d).map_err(|e| e.to_string())?;
    data["fonts"] = serde_json::json!(families);
    for (value, block) in data["blocks"].as_array_mut().into_iter().flatten().zip(&d.blocks) {
        match block {
            // The chart's words become outlines, since Typst is not given the fonts they use.
            Block::Figure { svg, .. } => value["svg"] = tree(svg).ok_or("The chart could not be drawn.")?.to_string(&usvg::WriteOptions::default()).into(),
            Block::Table { header, rows, .. } => value["columns"] = serde_json::json!(widths(header, rows)),
            _ => {}
        }
    }
    let world = Report { main: Source::new(file("report.typ"), TEMPLATE.into()), data_id: file("data.json"), data: Bytes::new(data.to_string().into_bytes()), fonts };
    let said = |d: &[SourceDiagnostic]| d.iter().map(|d| d.message.to_string()).collect::<Vec<_>>().join("; ");
    let paged = typst::compile::<typst_layout::PagedDocument>(&world).output.map_err(|e| format!("The PDF could not be laid out. ({})", said(&e)))?;
    let options = typst_pdf::PdfOptions {
        ident: Smart::Auto,
        creator: Smart::Custom(Some(format!("Prism Reliability {}", env!("CARGO_PKG_VERSION")))),
        timestamp: None,
        page_ranges: None,
        standards: typst_pdf::PdfStandards::new(&[typst_pdf::PdfStandard::Ua_1]).map_err(|e| format!("{e:?}"))?,
        tagged: true,
        pretty: false,
    };
    typst_pdf::pdf(&paged, &options).map_err(|e| format!("The PDF could not be written as an accessible file. Try Word or a web page. ({})", said(&e)))
}

pub(crate) fn write(d: &Document) -> Result<Vec<u8>, String> {
    // A character no bundled font has stops an accessible PDF, so the computer's fonts are tried then.
    compile(d, &BUNDLED, &[FONT]).or_else(|_| compile(d, &WITH_SYSTEM, &[&[FONT][..], &WIDER].concat()))
}

fn tree(svg: &str) -> Option<usvg::Tree> {
    usvg::Tree::from_str(svg, &usvg::Options { fontdb: SYSTEM.clone(), ..Default::default() }).ok()
}

/// A chart as a PNG at `scale` times its size, with that size in pixels before scaling.
pub(crate) fn png(svg: &str, scale: f32) -> Option<(Vec<u8>, f64, f64)> {
    let tree = tree(svg)?;
    let size = tree.size();
    let (width, height) = ((size.width() * scale) as u32, (size.height() * scale) as u32);
    let mut map = tiny_skia::Pixmap::new(width, height)?;
    map.fill(tiny_skia::Color::WHITE);
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut map.as_mut());
    Some((map.encode_png().ok()?, f64::from(size.width()), f64::from(size.height())))
}
