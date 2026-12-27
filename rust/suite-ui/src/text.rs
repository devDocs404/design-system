//! Fonts, and text shaped into rows of glyphs.

use crate::canvas::Canvas;
use cosmic_text::{
    fontdb, Attrs, AttrsList, CacheKeyFlags, Color, Family, FontSystem, Hinting, LayoutGlyph, Metrics, ShapeLine, Shaping, SwashCache,
    SwashContent, Weight, Wrap,
};
use std::cell::RefCell;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation;

const TAB_WIDTH: u16 = 8;

/// Which of the two fonts of a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Face {
    #[default]
    Sans,
    Mono,
}

/// `size` is in real pixels here, in logical ones in `Ui`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub face: Face,
    pub size: f32,
    /// 100 to 900; 400 is normal.
    pub weight: u16,
    pub italic: bool,
}

impl Style {
    pub const fn new(face: Face, size: f32) -> Style {
        Style { face, size, weight: 400, italic: false }
    }
    pub const fn weight(self, weight: u16) -> Style {
        Style { weight, ..self }
    }
}

/// A part of a text with its own look.
#[derive(Clone, Debug)]
pub struct Span<'a> {
    pub text: &'a str,
    pub style: Style,
    /// None: the color that the text is drawn in.
    pub color: Option<u32>,
}

/// All fonts of the app. A clone is the same fonts.
#[derive(Clone)]
pub struct Fonts(Rc<RefCell<Inner>>);

struct Inner {
    sys: FontSystem,
    images: SwashCache,
    sans: String,
    mono: String,
    /// The system's fonts are loaded only when a character needs them: that takes 50 to 100 ms.
    system: bool,
}

/// One row on screen, `height` high with its text at `baseline`. Positions are units from the start of the text it was shaped from.
pub struct Row {
    pub start: usize,
    pub end: usize,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
    /// Left to right on screen; `start` and `end` in units.
    pub glyphs: Vec<LayoutGlyph>,
}

/// A piece of text, shaped and wrapped. Always at least one row.
pub struct Para {
    pub rows: Vec<Row>,
    /// Where the caret can stand: the start of each character as people see it, and the end.
    stops: Vec<usize>,
}

/// What stands for a unit that has no picture, or would end the paragraph for the shaper.
fn shown(c: char) -> char {
    match c {
        '\t' => c,
        '\u{2028}' | '\u{2029}' => char::REPLACEMENT_CHARACTER,
        _ if c.is_control() => char::REPLACEMENT_CHARACTER,
        _ => c,
    }
}

impl Fonts {
    /// `data` are font files; `sans` and `mono` name the ones to use.
    pub fn new(data: &[&'static [u8]], sans: &str, mono: &str) -> Fonts {
        let mut db = fontdb::Database::new();
        for d in data {
            db.load_font_source(fontdb::Source::Binary(std::sync::Arc::new(*d)));
        }
        let sys = FontSystem::new_with_locale_and_db("en-US".to_string(), db);
        Fonts(Rc::new(RefCell::new(Inner { sys, images: SwashCache::new(), sans: sans.into(), mono: mono.into(), system: false })))
    }

    /// Changes a font. False when the system has none of that name; then nothing changes.
    /// Texts that are already shaped keep their old look.
    pub fn set_family(&self, face: Face, name: &str) -> bool {
        let mut f = self.0.borrow_mut();
        if !f.has(name) && !(f.load_system() && f.has(name)) {
            return false;
        }
        match face {
            Face::Sans => f.sans = name.into(),
            Face::Mono => f.mono = name.into(),
        }
        true
    }

    /// The names of all fonts, sorted. Loads the system's.
    pub fn families(&self) -> Vec<String> {
        let mut f = self.0.borrow_mut();
        f.load_system();
        let mut all: Vec<String> = f.sys.db().faces().filter_map(|i| i.families.first()).map(|n| n.0.clone()).collect();
        all.sort();
        all.dedup();
        all
    }

    /// Ascent and descent in pixels.
    pub fn metrics(&self, style: Style) -> (f32, f32) {
        let l = self.0.borrow_mut().shape(&[Span { text: "x", style, color: None }], "x", None);
        l.first().map_or((style.size, 0.0), |l| (l.max_ascent, l.max_descent))
    }

    pub fn para(&self, text: &[u16], style: Style, wrap: Option<f32>) -> Para {
        let mut s = String::with_capacity(text.len());
        s.extend(char::decode_utf16(text.iter().copied()).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)));
        self.rich(&[Span { text: &s, style, color: None }], wrap)
    }

    /// Text in several styles, wrapped at `wrap` pixels.
    pub fn rich(&self, spans: &[Span], wrap: Option<f32>) -> Para {
        // What is shown, and the UTF-16 unit of each byte of it.
        let mut s = String::new();
        let mut unit_of: Vec<u32> = Vec::new();
        let mut unit = 0;
        let mut shown_spans = Vec::with_capacity(spans.len());
        for p in spans {
            let from = s.len();
            for c in p.text.chars() {
                let show = shown(c);
                s.push(show);
                unit_of.resize(unit_of.len() + show.len_utf8(), unit);
                unit += c.len_utf16() as u32;
            }
            shown_spans.push((from..s.len(), p));
        }
        unit_of.push(unit);
        let len = unit as usize;
        let shown_spans: Vec<Span> = shown_spans.iter().map(|(r, p)| Span { text: &s[r.clone()], ..(*p).clone() }).collect();

        let mut f = self.0.borrow_mut();
        let mut lines = f.shape(&shown_spans, &s, wrap);
        let missing = |l: &cosmic_text::LayoutLine| l.glyphs.iter().any(|g| g.glyph_id == 0 && !s[g.start..g.end].starts_with('\t'));
        if !f.system && lines.iter().any(missing) {
            f.load_system();
            lines = f.shape(&shown_spans, &s, wrap);
        }

        let first = spans.first().map_or(Style::new(Face::Sans, 14.0), |p| p.style);
        let mut rows: Vec<Row> = Vec::with_capacity(lines.len().max(1));
        for l in lines {
            let mut glyphs = l.glyphs;
            for g in &mut glyphs {
                g.start = unit_of[g.start] as usize;
                g.end = unit_of[g.end] as usize;
            }
            // Spaces that did not fit have no glyph: they belong to the row before.
            let Some(start) = glyphs.iter().map(|g| g.start).min() else { continue };
            let start = if rows.is_empty() { 0 } else { start };
            if let Some(last) = rows.last_mut() {
                last.end = start;
            }
            let size = glyphs.iter().map(|g| g.font_size).fold(0.0, f32::max);
            let (height, baseline) = row_height(size, l.max_ascent, l.max_descent);
            rows.push(Row { start, end: len, width: glyphs.iter().map(|g| g.x + g.w).fold(0.0, f32::max), height, baseline, glyphs });
        }
        if rows.is_empty() {
            let l = f.shape(&[Span { text: "x", style: first, color: None }], "x", None);
            let (up, down) = l.first().map_or((first.size, 0.0), |l| (l.max_ascent, l.max_descent));
            let (height, baseline) = row_height(first.size, up, down);
            rows.push(Row { start: 0, end: len, width: 0.0, height, baseline, glyphs: Vec::new() });
        }
        let mut stops: Vec<usize> = s.grapheme_indices(true).map(|(i, _)| unit_of[i] as usize).collect();
        stops.push(len);
        Para { rows, stops }
    }

    /// Draws a row's glyphs with the origin at `x`, `baseline`. `color` gets the glyph's first unit.
    pub fn draw(&self, row: &Row, x: f32, baseline: f32, color: impl Fn(usize) -> u32, out: &mut dyn Canvas) {
        let f = &mut *self.0.borrow_mut();
        let view = out.visible();
        for g in &row.glyphs {
            if x + g.x > view.right() || x + g.x + g.w * 2.0 < view.x {
                continue;
            }
            let p = g.physical((x, baseline), 1.0);
            let Some(im) = f.images.get_image(&mut f.sys, p.cache_key) else { continue };
            let (gx, gy) = (p.x + im.placement.left, p.y - im.placement.top);
            let (w, h) = (im.placement.width as i32, im.placement.height as i32);
            match im.content {
                SwashContent::Mask => {
                    let c = g.color_opt.map_or_else(|| color(g.start), |c| c.0 & 0xFF_FFFF);
                    out.mask(gx, gy, w, h, &im.data, c);
                }
                SwashContent::Color => out.rgba(gx, gy, w, h, &im.data),
                SwashContent::SubpixelMask => {}
            }
        }
    }
}

/// The suite's text rhythm: 14 px text on 20 px rows.
fn row_height(size: f32, up: f32, down: f32) -> (f32, f32) {
    let h = (size * 20.0 / 14.0).max(up + down).round();
    (h, ((h - up - down) / 2.0 + up).round())
}

impl Inner {
    fn has(&self, name: &str) -> bool {
        self.sys.db().faces().any(|i| i.families.iter().any(|f| f.0 == name))
    }

    /// Adds the system's fonts. True when that changed something.
    fn load_system(&mut self) -> bool {
        if self.system {
            return false;
        }
        self.system = true;
        // A new font system: the old one has cached that the character has no font.
        let old = std::mem::replace(&mut self.sys, FontSystem::new_with_locale_and_db(String::new(), fontdb::Database::new()));
        let (locale, mut db) = old.into_locale_and_db();
        db.load_system_fonts();
        self.sys = FontSystem::new_with_locale_and_db(locale, db);
        self.images = SwashCache::new();
        true
    }

    fn shape(&mut self, spans: &[Span], all: &str, wrap: Option<f32>) -> Vec<cosmic_text::LayoutLine> {
        let Some(first) = spans.first() else { return Vec::new() };
        let attrs = |p: &Span| {
            let s = p.style;
            let family = if s.face == Face::Sans { &self.sans } else { &self.mono };
            let mut a = Attrs::new().family(Family::Name(family)).weight(Weight(s.weight));
            if s.italic {
                a = a.cache_key_flags(CacheKeyFlags::FAKE_ITALIC);
            }
            if s.size != first.style.size {
                a = a.metrics(Metrics::new(s.size, s.size));
            }
            match p.color {
                Some(c) => a.color(Color(c | 0xFF00_0000)),
                None => a,
            }
        };
        let mut list = AttrsList::new(&attrs(first));
        let mut at = 0;
        for p in spans {
            if spans.len() > 1 && !p.text.is_empty() {
                list.add_span(at..at + p.text.len(), &attrs(p));
            }
            at += p.text.len();
        }
        let line = ShapeLine::new(&mut self.sys, all, &list, Shaping::Advanced, TAB_WIDTH);
        let mode = if wrap.is_some() { Wrap::WordOrGlyph } else { Wrap::None };
        line.layout(first.style.size, wrap, mode, None, None, Hinting::Disabled)
    }
}

impl Para {
    /// Width of the widest row and height of all.
    pub fn size(&self) -> (f32, f32) {
        self.rows.iter().fold((0.0, 0.0), |s, r| (f32::max(s.0, r.width), s.1 + r.height))
    }

    /// The row that holds `at`. Where a row wraps: the lower one, or the upper one with `upstream`.
    pub fn row_of(&self, at: usize, upstream: bool) -> usize {
        let r = self.rows.partition_point(|r| r.start <= at).max(1) - 1;
        r - (upstream && r > 0 && self.rows[r].start == at) as usize
    }

    /// Where the characters of a glyph start, and its end: more than two for a ligature.
    fn stops_in(&self, g: &LayoutGlyph) -> &[usize] {
        let a = self.stops.partition_point(|&s| s < g.start);
        let b = self.stops.partition_point(|&s| s <= g.end);
        &self.stops[a..b.max(a)]
    }

    /// How far into the glyph `at` is, 0 to 1, in reading order.
    fn part(&self, g: &LayoutGlyph, at: usize) -> f32 {
        if at <= g.start {
            return 0.0;
        }
        if at >= g.end {
            return 1.0;
        }
        let s = self.stops_in(g);
        let n = s.len().saturating_sub(1).max(1);
        s.iter().filter(|&&p| p > g.start && p <= at).count() as f32 / n as f32
    }

    pub fn x_of(&self, row: usize, at: usize) -> f32 {
        let row = &self.rows[row];
        let edge = |g: &LayoutGlyph, part: f32| g.x + g.w * if g.level.is_rtl() { 1.0 - part } else { part };
        if let Some(g) = row.glyphs.iter().find(|g| (g.start..g.end).contains(&at)) {
            return edge(g, self.part(g, at));
        }
        // After the last glyph, or in spaces that have none.
        row.glyphs.iter().filter(|g| g.end <= at).max_by_key(|g| g.end).map_or(0.0, |g| edge(g, 1.0))
    }

    /// The caret place nearest to `x`, and whether it is the upper row's end.
    pub fn hit(&self, row: usize, x: f32) -> (usize, bool) {
        let r = &self.rows[row];
        let Some(first) = r.glyphs.first() else { return (r.start, false) };
        let g = r.glyphs.iter().rev().find(|g| g.x <= x).unwrap_or(first);
        let mut part = if g.w > 0.0 { ((x - g.x) / g.w).clamp(0.0, 1.0) } else { 0.0 };
        if g.level.is_rtl() {
            part = 1.0 - part;
        }
        let s = self.stops_in(g);
        let at = match s {
            [] => g.start,
            _ => s[(part * (s.len() - 1) as f32).round() as usize],
        };
        (at, at == r.end && row + 1 < self.rows.len())
    }

    /// The parts of a row between `from` and `to`, as x ranges.
    pub fn spans(&self, row: usize, from: usize, to: usize) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.rows[row].glyphs.iter().filter(move |g| g.start < to && g.end > from).map(move |g| {
            let (a, b) = (self.part(g, from), self.part(g, to));
            if g.level.is_rtl() {
                (g.x + g.w * (1.0 - b), g.x + g.w * (1.0 - a))
            } else {
                (g.x + g.w * a, g.x + g.w * b)
            }
        })
    }
}

