//! One line chart of a coefficient, as SVG, for the window and for reports alike. Resting the pointer on a point shows
//! its values; the tables beside the chart give the same numbers in text.

use std::fmt::Write;

pub struct Mark {
    /// Under the axis.
    pub label: String,
    /// Shown when the pointer rests on it.
    pub tip: String,
    pub value: Option<f64>,
    pub range: Option<(f64, f64)>,
    pub below: bool,
}

pub struct Chart {
    /// What the chart shows, for people who cannot see it.
    pub alt: String,
    pub x: String,
    pub y: String,
    pub marks: Vec<Mark>,
    /// The line to stay above, and its name.
    pub threshold: Option<(f64, String)>,
    /// Many windows along a project, drawn as a line alone, rather than a few rounds with their intervals.
    pub rolling: bool,
    pub number: crate::Style,
}

const W: f64 = 680.0;
const H: f64 = 300.0;
const LEFT: f64 = 58.0;
const RIGHT: f64 = 24.0;
const TOP: f64 = 16.0;
const BOTTOM: f64 = 52.0;
const LINE: &str = "#6555c4";
const TEXT: &str = "#565c80";
const GRID: &str = "#e3e2f0";

/// Characters that XML cannot hold are left out.
pub(crate) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
    out
}

/// Cut to about `width` pixels.
fn fitted(s: &str, width: f64) -> String {
    let room = (width / 6.6).max(1.0) as usize;
    if s.chars().count() <= room { s.into() } else { s.chars().take(room.saturating_sub(1)).chain(['…']).collect() }
}

impl Chart {
    pub fn svg(&self) -> String {
        let n = self.marks.len().max(1);
        let numbers = self.marks.iter().flat_map(|m| [m.value, m.range.map(|r| r.0)]).flatten().chain(self.threshold.iter().map(|t| t.0));
        let bottom = (numbers.fold(0.0f64, f64::min) * 5.0).floor() / 5.0;
        let slot = (W - LEFT - RIGHT) / n as f64;
        let at = |i: usize| LEFT + slot * (i as f64 + 0.5);
        let y = |v: f64| TOP + (1.0 - v.min(1.0)) / (1.0 - bottom) * (H - TOP - BOTTOM);
        let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"{W}\" height=\"{H}\" role=\"img\" aria-label=\"{}\" font-family=\"'Inter Variable', Arial, sans-serif\" font-size=\"12\" fill=\"{TEXT}\">", escape(&self.alt));

        let steps = ((1.0 - bottom) * 5.0).round() as i32;
        let every = if steps > 8 { 2 } else { 1 };
        for k in (0..=steps).step_by(every) {
            let v = 1.0 - f64::from(k) / 5.0;
            let label = format!("{v:.1}").replace("-0.0", "0.0").replace('-', "−");
            let _ = write!(s, "<path d=\"M{LEFT} {0:.1}H{1}\" stroke=\"{GRID}\"/><text x=\"{2}\" y=\"{3:.1}\" text-anchor=\"end\">{label}</text>", y(v), W - RIGHT, LEFT - 8.0, y(v) + 4.0);
        }
        let _ = write!(s, "<text transform=\"translate(14 {:.1}) rotate(-90)\" text-anchor=\"middle\">{}</text>", (TOP + H - BOTTOM) / 2.0, escape(&fitted(&self.y, H - TOP - BOTTOM)));
        let _ = write!(s, "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>", (LEFT + W - RIGHT) / 2.0, H - 8.0, escape(&self.x));

        // Labels under the axis, thinned when they would run into each other.
        let labelled = if self.rolling { n.div_ceil(6) } else { (44.0 / slot).ceil().max(1.0) as usize };
        for (i, m) in self.marks.iter().enumerate().step_by(labelled) {
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{}\" text-anchor=\"middle\">{}</text>", at(i), H - BOTTOM + 18.0, escape(&fitted(&m.label, slot * labelled as f64 - 6.0)));
        }

        if let Some((v, _)) = &self.threshold {
            let _ = write!(s, "<path d=\"M{LEFT} {0:.1}H{1}\" stroke=\"{TEXT}\" stroke-width=\"1.5\" stroke-dasharray=\"6 4\"/>", y(*v), W - RIGHT);
        }
        let mut path = String::new();
        let mut pen = 'M';
        for (i, m) in self.marks.iter().enumerate() {
            match m.value {
                Some(v) => {
                    let _ = write!(path, "{pen}{:.1} {:.1}", at(i), y(v));
                    pen = 'L';
                }
                None => pen = 'M',
            }
        }
        for (i, m) in self.marks.iter().enumerate() {
            if let Some((low, high)) = m.range {
                let _ = write!(s, "<path d=\"M{0:.1} {1:.1}V{2:.1}M{3:.1} {1:.1}h8M{3:.1} {2:.1}h8\" stroke=\"{LINE}\" stroke-opacity=\"0.55\" stroke-width=\"1.5\" fill=\"none\"/>", at(i), y(low), y(high), at(i) - 4.0);
            }
        }
        if !path.is_empty() {
            let _ = write!(s, "<path d=\"{path}\" fill=\"none\" stroke=\"{LINE}\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>");
        }
        // A dot for each round. Along a rolling line, only the lowest point has one.
        let lowest = self.marks.iter().enumerate().filter_map(|(i, m)| Some((i, m.value?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|l| l.0);
        let named = if self.rolling { lowest } else { self.marks.iter().rposition(|m| m.value.is_some()) };
        for (i, m) in self.marks.iter().enumerate() {
            let Some(v) = m.value.filter(|_| !self.rolling || Some(i) == lowest) else { continue };
            let (fill, ring) = if m.below { ("#fff", LINE) } else { (LINE, "#fff") };
            let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"5\" fill=\"{fill}\" stroke=\"{ring}\" stroke-width=\"2\"/>", at(i), y(v));
        }
        const OVER: &str = "paint-order=\"stroke\" stroke=\"#fff\" stroke-width=\"4\" stroke-linejoin=\"round\"";
        if let Some((v, name)) = &self.threshold {
            let _ = write!(s, "<text x=\"{}\" y=\"{:.1}\" {OVER}>{}</text>", LEFT + 4.0, y(*v) - 6.0, escape(name));
        }
        if let Some((i, v)) = named.and_then(|i| Some((i, self.marks[i].value?))) {
            // Beside the dot, on whichever side has room.
            let (dx, anchor) = if at(i) > W - RIGHT - 60.0 { (-11.0, "end") } else { (11.0, "start") };
            let _ = write!(s, "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" font-weight=\"600\" fill=\"#151a3d\" {OVER}>{}</text>", at(i) + dx, y(v) + if self.rolling { 14.0 } else { 4.0 }, (self.number)(v));
        }
        for (i, m) in self.marks.iter().enumerate() {
            let _ = write!(s, "<rect x=\"{:.1}\" y=\"{TOP}\" width=\"{slot:.1}\" height=\"{:.1}\" fill=\"#fff\" fill-opacity=\"0\"><title>{}</title></rect>", LEFT + slot * i as f64, H - TOP - BOTTOM, escape(&m.tip));
        }
        s.push_str("</svg>");
        s
    }
}
