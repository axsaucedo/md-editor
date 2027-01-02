// A trial: the page drawn by Skia in place of Core Text and Core Graphics, which would also work on Linux. It measures letters
// into the same places and draws the same things, so all else on the page does not know who drew it.
use super::*;
use micro_mermaid::{Shape, Step};
use skia_safe::textlayout::{FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextDirection, TextStyle, TypefaceFontProvider};
use skia_safe::font_arguments::{VariationPosition, variation_position::Coordinate};
use skia_safe::{FontArguments, FourByteTag, AlphaType, Borrows, Canvas, Color4f, ColorType, Data, Font, FontHinting, FontMgr, GlyphId, ImageInfo, Paint, PaintStyle, PathBuilder, PathEffect, Point, RRect, SamplingOptions, PixelGeometry, Surface, SurfaceProps, SurfacePropsFlags, TileMode, Typeface, gradient, shaders, surfaces};
use unicode_segmentation::UnicodeSegmentation;

/// Letters beside each other with one font and one colour.
struct Run {
    font: Font,
    glyphs: Vec<GlyphId>,
    at: Vec<Point>,
    ink: Rgb,
}

pub struct Runs(Vec<Run>);

/// A font, its size, and the room that each of its letters needs beside what Skia gives it, to be as wide as by Core Text.
struct Known {
    /// None for a free one.
    #[cfg(target_os = "macos")]
    font: Option<apple::Font>,
    face: Typeface,
    size: f64,
    room: f64,
}

pub struct Fonts {
    named: TypefaceFontProvider,
    all: FontCollection,
    known: HashMap<String, Known>,
    /// The free fonts in place of Apple's, if MD_FONTS names their folder: text, bold, code, bold code, the same 4 in italics, and those for what these do not have.
    free: Vec<Typeface>,
    /// Which font has the letters that another one does not have, as Core Text says.
    others: HashMap<(String, String), String>,
    /// A colour as Core Text shows it.
    inks: HashMap<Rgb, Rgb>,
}

impl Default for Fonts {
    fn default() -> Fonts {
        let (named, mut all) = (TypefaceFontProvider::new(), FontCollection::new());
        all.set_asset_font_manager(Some(named.clone().into()));
        Fonts { named, all, free: std::env::var("MD_FONTS").map(|f| free(&f)).unwrap_or_default(), known: HashMap::new(), others: HashMap::new(), inks: HashMap::new() }
    }
}

/// The free fonts of a folder, or none if 1 of them is missing.
fn free(folder: &str) -> Vec<Typeface> {
    let one = |(file, weight): (&str, f32)| {
        let face = FontMgr::new().new_from_data(Data::new_copy(&std::fs::read(format!("{folder}/{file}.ttf")).ok()?), None)?;
        let axis = [Coordinate { axis: FourByteTag::from_chars('w', 'g', 'h', 't'), value: weight }];
        let own = face.clone_with_arguments(&FontArguments::new().set_variation_design_position(VariationPosition { coordinates: &axis }));
        Some(own.unwrap_or(face))
    };
    [("Inter", 400.0), ("Inter", 700.0), ("JetBrainsMono", 400.0), ("JetBrainsMono", 700.0), ("Inter-Italic", 400.0), ("Inter-Italic", 700.0), ("JetBrainsMono-Italic", 400.0), ("JetBrainsMono-Italic", 700.0), ("NotoSansArabic", 400.0), ("NotoSansSC", 400.0), ("Noto-COLRv1", 400.0)].into_iter().map(one).collect::<Option<_>>().unwrap_or_default()
}

/// Why there would be no letters, where only the free fonts can draw them.
#[cfg(not(target_os = "macos"))]
pub fn no_fonts() -> Option<String> {
    let folder = std::env::var("MD_FONTS").unwrap_or_default();
    free(&folder).is_empty().then(|| "MD_FONTS has to name the folder of the 7 free fonts, which python3 tests/on_linux.py fetches".into())
}

impl Fonts {
    #[cfg(target_os = "macos")]
    fn add(&mut self, name: &str, font: apple::Font, sample: &str) {
        if self.known.contains_key(name) {
            return;
        }
        // SAFETY: a font that is alive.
        let (Some(face), size) = (unsafe { Typeface::from_ct_font(apple::raw(&font)) }, apple::height(&font)) else { return };
        self.named.register_typeface(face.clone(), name);
        // Each size of the system font has its own spacing, which Skia takes from another size.
        let mut b = ParagraphBuilder::new(ParagraphStyle::new().set_apply_rounding_hack(false), self.all.clone());
        b.push_style(&style(name, size)).add_text(sample);
        let mut p = b.build();
        p.layout(1e6);
        let room = (apple::wide(&font, sample) - p.max_intrinsic_width() as f64) / sample.graphemes(true).count() as f64;
        self.known.insert(name.into(), Known { font: Some(font), face, size, room });
    }

    /// The font for what is one letter to a reader, if that of its text does not have it.
    fn other(&mut self, name: &str, letter: &str) -> String {
        let Some(known) = self.known.get(name) else { return name.into() };
        if letter.chars().all(|c| c.is_ascii() || known.face.unichar_to_glyph(c as i32) != 0) {
            return name.into();
        }
        let key = (name.to_string(), letter.to_string());
        if let Some(n) = self.others.get(&key) {
            return n.clone();
        }
        #[cfg(target_os = "macos")]
        if let Some(font) = known.font.clone() {
            let (other, font) = apple::other(&font, name, letter);
            self.add(&other, font, letter);
            self.others.insert(key, other.clone());
            return other;
        }
        let Some((n, face)) = self.free.iter().enumerate().skip(8).find(|(_, f)| f.unichar_to_glyph(letter.chars().next().unwrap_or(' ') as i32) != 0) else { return name.into() };
        let (other, face, size) = (format!("free {n} for {name}"), face.clone(), known.size);
        if !self.known.contains_key(&other) {
            self.named.register_typeface(face.clone(), other.as_str());
            self.known.insert(other.clone(), Known { #[cfg(target_os = "macos")] font: None, face, size, room: 0.0 });
        }
        self.others.insert(key, other.clone());
        other
    }
}

/// A picture from what its file has in it.
pub fn picture(data: &[u8]) -> Option<skia_safe::Image> {
    skia_safe::Image::from_encoded(Data::new_copy(data))?.make_raster_image(None, None)
}

/// Core Text takes the colour of letters in another space than that of the page, where it is a bit lighter: Apple's Generic RGB, in sRGB.
fn shown(k: Rgb) -> Rgb {
    let [r, g, b] = [k.0, k.1, k.2].map(|v| (v as f64 / 255.0).powf(1.8));
    let of = |[x, y, z]: [f64; 3]| {
        let v = (x * r + y * g + z * b).clamp(0.0, 1.0);
        ((if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
    };
    (of([1.02525, -0.02656, 0.0013]), of([0.01941, 0.94804, 0.03259]), of([-0.00176, -0.00144, 1.00321]))
}

/// A PNG of the pixels of a page.
#[cfg(not(target_os = "macos"))]
pub fn png(px: Vec<u8>, w: usize, h: usize) -> Option<Vec<u8>> {
    let info = ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Premul, None);
    let image = skia_safe::images::raster_from_data(&info, Data::new_copy(&px), w * 4)?;
    Some(image.encode(None, skia_safe::EncodedImageFormat::PNG, None)?.as_bytes().to_vec())
}

/// The pixels of a picture, how wide it is and how high.
#[cfg(not(target_os = "macos"))]
pub fn pixels(file: &str) -> Option<(Vec<u8>, usize, usize)> {
    let image = picture(&std::fs::read(file).ok()?)?;
    let (w, h) = (image.width() as usize, image.height() as usize);
    let (info, mut px) = (ImageInfo::new((w as i32, h as i32), ColorType::RGBA8888, AlphaType::Premul, None), vec![0; w * h * 4]);
    image.read_pixels(&info, &mut px, w * 4, (0, 0), skia_safe::image::CachingHint::Allow).then_some((px, w, h))
}

fn style(name: &str, size: f64) -> TextStyle {
    let mut style = TextStyle::new();
    style.set_font_size(size as f32).set_font_families(&[name]).set_subpixel(true).set_font_hinting(FontHinting::None);
    style
}

/// Whether a text goes from right to left, which Skia does not look for itself.
fn back(text: &[Letter]) -> bool {
    text.iter().find(|t| t.0.is_alphabetic()).is_some_and(|t| matches!(t.0, '\u{590}'..'\u{900}' | '\u{fb1d}'..'\u{fe00}' | '\u{fe70}'..'\u{ff00}'))
}

/// The room before and behind code in a line, which the letter before it has.
fn around(text: &[Letter], i: usize, hard: bool, u: f64) -> f64 {
    let code = |t: &Letter| t.2.code && !t.2.mark && !hard;
    match text.get(i + 1) {
        Some(n) if n.2 != text[i].2 && code(n) => 3.5 * u,
        Some(n) if n.2 != text[i].2 && code(&text[i]) => 3.0 * u,
        _ => 0.0,
    }
}

impl Page {
    /// The name that Skia knows a font by. It is the very font that Core Text would use.
    fn named(&mut self, size: f64, st: Style) -> String {
        let (bold, italic, mono) = (st.bold && !st.mark, st.italic && !st.mark, st.code || st.mark);
        let name = format!("{} {bold} {italic} {mono}", (size * 10.0) as u32);
        if let Some(face) = self.skia.as_ref().and_then(|f| f.free.get(4 * italic as usize + 2 * mono as usize + bold as usize)).cloned() {
            let fonts = self.skia.as_mut().expect("drawn by Skia");
            if !fonts.known.contains_key(&name) {
                fonts.named.register_typeface(face.clone(), name.as_str());
                fonts.known.insert(name.clone(), Known { #[cfg(target_os = "macos")] font: None, face, size: if mono { size * 0.84 } else { size }, room: 0.0 });
            }
            return name;
        }
        #[cfg(target_os = "macos")]
        {
            let font = self.font(size, st);
            self.skia.as_mut().expect("drawn by Skia").add(&name, font, "nnnnnnnn");
        }
        name
    }

    fn lay_by_skia(&mut self, text: &[Letter], size: f64, width: f64, hard: bool) -> Paragraph {
        let mut tabs = vec![];
        let p = self.lay_with(text, size, width, hard, &tabs);
        if !text.iter().any(|t| t.0 == '\t') {
            return p;
        }
        // A tab goes on to the next of the places that Core Text has for it, each 28 pixels.
        let mut p = if width < 1e6 { self.lay_with(text, size, 1e6, hard, &tabs) } else { p };
        let (xs, mut more) = (places(&mut p, text), 0.0);
        for i in (0..text.len()).filter(|i| text[*i].0 == '\t') {
            let to = (((xs[i] + more) / 28.0 + 0.001).floor() + 1.0) * 28.0;
            tabs.push(to - xs[i + 1] - more);
            more = to - xs[i + 1];
        }
        self.lay_with(text, size, width, hard, &tabs)
    }

    fn lay_with(&mut self, text: &[Letter], size: f64, width: f64, hard: bool, tabs: &[f64]) -> Paragraph {
        let mut line = ParagraphStyle::new();
        line.set_apply_rounding_hack(false);
        if back(text) {
            line.set_text_direction(TextDirection::RTL);
        }
        let u = self.u;
        // The font of each letter.
        let all: String = text.iter().map(|t| t.0).collect();
        let mut main: Option<(Style, String)> = None;
        let mut names: Vec<String> = Vec::with_capacity(text.len());
        for g in all.graphemes(true) {
            let st = text[names.len()].2;
            if main.as_ref().is_none_or(|m| m.0 != st) {
                main = Some((st, self.named(if st.mark { size.min(SIZE * u) } else { size }, st)));
            }
            let name = &main.as_ref().expect("just set").1;
            let name = self.skia.as_mut().expect("drawn by Skia").other(name, g);
            names.extend(std::iter::repeat_n(name, g.chars().count()));
        }
        let fonts = self.skia.as_ref().expect("drawn by Skia");
        let mut tabs = tabs.iter();
        let rooms: Vec<f64> = (0..text.len()).map(|i| around(text, i, hard, u) + fonts.known.get(&names[i]).map_or(0.0, |k| k.room) + if text[i].0 == '\t' { tabs.next().copied().unwrap_or(0.0) } else { 0.0 }).collect();
        let mut b = ParagraphBuilder::new(&line, fonts.all.clone());
        let mut i = 0;
        while i < text.len() {
            let count = (i..text.len()).take_while(|n| names[*n] == names[i] && rooms[*n] == rooms[i]).count();
            let mut style = style(&names[i], fonts.known.get(&names[i]).map_or(size, |k| k.size));
            style.set_letter_spacing(rooms[i] as f32);
            b.push_style(&style).add_text(text[i..i + count].iter().map(|t| t.0).collect::<String>());
            b.pop();
            i += count;
        }
        let mut p = b.build();
        p.layout(width as f32);
        p
    }

    /// The same as `measure`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn measure_by_skia(&mut self, text: &[Letter], size: f64, width: f64, hard: bool, x: f64, y: f64, height: f64) -> Vec<Piece> {
        // Signs in a text that begin a new row, as Core Text has it. Skia would do so inside of a piece, or not at all.
        let ends = |t: &Letter| matches!(t.0, '\u{b}' | '\u{c}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
        if text.iter().any(ends) {
            return text.split_inclusive(ends).flat_map(|row| {
                let row: Vec<Letter> = row.iter().map(|t| if ends(t) { (' ', t.1, t.2) } else { *t }).collect();
                self.measure_by_skia(&row, size, width, hard, x, y, height)
            }).collect();
        }
        let mut laid = self.lay_by_skia(text, size, 1e6, hard);
        let mut wide = widths(&mut laid, text);
        // Core Text has the room behind code also at the end of the text.
        let last = if text[text.len() - 1].2.code && !text[text.len() - 1].2.mark && !hard { 3.0 * self.u } else { 0.0 };
        if fit(&wide, text, hard) + last <= width {
            return vec![self.piece(text, laid, hard, x, y, height)];
        }
        let all: String = text.iter().map(|t| t.0).collect();
        // Before which letters a line may begin, and where what is 1 letter to a reader begins.
        let count = |bytes: usize| all[..bytes].chars().count();
        let mut may: Vec<usize> = if hard { vec![] } else { unicode_linebreak::linebreaks(&all).map(|(i, _)| count(i)).collect() };
        if !hard {
            // 3 newer rules, as macOS has them: an option as -C stays whole, and a path may begin a line, and go on with a number.
            let at = |i: usize| text.get(i).map_or(' ', |t| t.0);
            may.retain(|i| *i == text.len() || at(i - 1) != '-' || *i > 1 && !at(i - 2).is_whitespace());
            may.extend((1..text.len()).filter(|i| at(*i) == '/' && at(i - 1) == ' ' || at(i - 1) == '/' && at(*i).is_ascii_digit()));
            may.sort_unstable();
            may.dedup();
        }
        let whole: Vec<usize> = all.grapheme_indices(true).skip(1).map(|(i, _)| count(i)).chain([text.len()]).collect();
        let tabs = text.iter().any(|t| t.0 == '\t');
        let (mut c, mut out) = (0, vec![]);
        while c < text.len() {
            if c > 0 && tabs {
                // A tab is as wide as its place in the line says.
                let w = { let mut p = self.lay_by_skia(&text[c..], size, 1e6, hard); widths(&mut p, &text[c..]) };
                wide.splice(c.., w);
            }
            let fits = |to: &usize| fit(&wide[c..*to], &text[c..*to], hard) + if *to == text.len() { last } else { 0.0 } <= width;
            // As in Core Text, a path goes to the next line alone only if the blank before it has no room.
            let path = |i: usize| !hard && i < text.len() && text[i].0 == '/' && text[i - 1].0 == ' ' && fit(&wide[c..i], &text[c..i], true) <= width;
            let after = |v: &[usize], bars: bool| v.iter().copied().skip_while(|i| *i <= c).take_while(fits).filter(|i| !bars || !path(*i)).last();
            // In a word only if it is too long for a whole line.
            let to = after(&may, true).or_else(|| after(&whole, false)).or_else(|| whole.iter().copied().find(|i| *i > c)).unwrap_or(text.len());
            let to = cut(text, c, to, hard);
            let laid = self.lay_by_skia(&text[c..to], size, 1e6, hard);
            out.push(self.piece(&text[c..to], laid, hard, x, y, height));
            c = to;
        }
        out
    }

    fn piece(&mut self, text: &[Letter], mut p: Paragraph, hard: bool, x: f64, y: f64, height: f64) -> Piece {
        let base = p.alphabetic_baseline();
        // In RTL all stands at the right end of the line.
        let left = p.get_line_metrics().first().map_or(0.0, |l| l.left);
        let mut inks: Vec<Rgb> = vec![];
        for t in text {
            inks.extend(std::iter::repeat_n(self.shown(ink(t.2, hard)), t.0.len_utf8()));
        }
        let (mut runs, mut up, mut down): (Vec<Run>, f64, f64) = (vec![], 0.0, 0.0);
        p.visit(|_, run| {
            let Some(run) = run else { return };
            let font = run.font();
            let m = font.metrics().1;
            (up, down) = (up.max(-m.ascent as f64), down.max(m.descent as f64));
            let (from, mut new) = (run.origin(), true);
            for ((g, at), byte) in run.glyphs().iter().zip(run.positions()).zip(run.utf8_starts()) {
                let ink = inks.get(*byte as usize).copied().unwrap_or(INK);
                if new || runs.last().is_none_or(|r| r.ink != ink) {
                    runs.push(Run { font: font.clone(), glyphs: vec![], at: vec![], ink });
                    new = false;
                }
                let r = runs.last_mut().expect("one was pushed");
                r.glyphs.push(*g);
                r.at.push(Point::new(from.x + at.x - left as f32, from.y + at.y - base));
            }
        });
        let mut xs: Vec<f64> = places(&mut p, text).into_iter().map(|v| x + v - left).collect();
        // By Core Text a letter begins in the middle of the room that was put before it.
        for (i, x) in xs[1..text.len()].iter_mut().enumerate() {
            *x -= around(text, i, hard, self.u) / 2.0;
        }
        Piece { line: Line::Skia(Runs(runs)), x, base: y + (height + up - down) / 2.0, offs: text.iter().map(|t| t.1).collect(), xs, rainbow: false }
    }

    fn shown(&mut self, k: Rgb) -> Rgb {
        *self.skia.as_mut().expect("drawn by Skia").inks.entry(k).or_insert_with(|| shown(k))
    }
}

/// How wide each letter of a laid out line is. What belongs to the sign before it has no width.
fn widths(p: &mut Paragraph, text: &[Letter]) -> Vec<f64> {
    let mut unit = 0;
    text.iter().map(|t| {
        let g = p.get_glyph_info_at_utf16_offset(unit).filter(|g| g.grapheme_cluster_text_range.start == unit);
        unit += t.0.len_utf16();
        g.map_or(0.0, |g| (g.grapheme_layout_bounds.right - g.grapheme_layout_bounds.left) as f64)
    }).collect()
}

/// The width of a line, in which the blanks at its end do not count unless it is code.
fn fit(wide: &[f64], text: &[Letter], hard: bool) -> f64 {
    let blanks = if hard { 0 } else { text.iter().rev().take_while(|t| t.0.is_whitespace()).count() };
    wide[..wide.len() - blanks].iter().sum()
}

/// Where each letter of a laid out line begins, and where the last one ends. What belongs to the sign before it, as an accent,
/// begins where that ends, as Core Text says.
fn places(p: &mut Paragraph, text: &[Letter]) -> Vec<f64> {
    let (mut xs, mut unit, mut end, mut far) = (vec![], 0, 0.0, 0.0f64);
    for t in text {
        if let Some(g) = p.get_glyph_info_at_utf16_offset(unit) {
            let (b, back) = (g.grapheme_layout_bounds, g.text_direction == TextDirection::RTL);
            let (from, to) = if back { (b.right, b.left) } else { (b.left, b.right) };
            let first = xs.is_empty() || g.grapheme_cluster_text_range.start == unit;
            end = to as f64;
            xs.push(if first { from as f64 } else { end });
            far = far.max(b.right as f64);
        } else {
            xs.push(end);
        }
        unit += t.0.len_utf16();
    }
    xs.push(if back(text) { p.get_line_metrics().first().map_or(0.0, |l| l.left) } else { far });
    xs
}

pub struct Skia<'a> {
    surface: Borrows<'a, Surface>,
}

fn paint([r, g, b, a]: [f64; 4]) -> Paint {
    let mut p = Paint::new(Color4f::new(r as f32, g as f32, b as f32, a as f32), None);
    p.set_anti_alias(true);
    p
}

fn shape(r: Rect, round: f64) -> RRect {
    let round = round.min(r.w / 2.0).min(r.h / 2.0).max(0.0) as f32;
    RRect::new_rect_xy(rect(r), round, round)
}

fn rect(r: Rect) -> skia_safe::Rect {
    skia_safe::Rect::from_xywh(r.x as f32, r.y as f32, r.w as f32, r.h as f32)
}

impl Skia<'_> {
    pub fn new(px: &mut [u8], w: usize, high: usize) -> Option<Skia<'_>> {
        let info = ImageInfo::new((w as i32, high as i32), ColorType::RGBA8888, AlphaType::Premul, None);
        // By itself Skia draws light letters thinner than Core Text. With these two they have the same weight, but for 3 of 100.
        let how = SurfaceProps::new_with_text_properties(SurfacePropsFlags::default(), PixelGeometry::Unknown, 0.0, 3.5);
        Some(Skia { surface: surfaces::wrap_pixels(&info, px, w * 4, Some(&how))? })
    }

    fn canvas(&mut self) -> &Canvas {
        self.surface.canvas()
    }
}

impl Brush for Skia<'_> {
    fn fill(&mut self, r: Rect, k: [f64; 4], round: f64) {
        self.canvas().draw_rrect(shape(r, round), &paint(k));
    }

    fn frame(&mut self, r: Rect, k: [f64; 4], wide: f64, round: f64) {
        let mut p = paint(k);
        p.set_style(PaintStyle::Stroke).set_stroke_width(wide as f32);
        self.canvas().draw_rrect(shape(r, round), &p);
    }

    fn image(&mut self, i: &Picture, r: Rect) {
        #[allow(irrefutable_let_patterns)]
        let Picture::Skia(i) = i else { return };
        let how = SamplingOptions::new(skia_safe::FilterMode::Linear, skia_safe::MipmapMode::Linear);
        self.canvas().draw_image_rect_with_sampling_options(i, None, rect(r), how, &Paint::default());
    }

    fn shape(&mut self, s: &Shape, from: (f64, f64), scale: f64, pen: picture::Pen) {
        let at = |p: &(f64, f64)| Point::new(p.0 as f32, p.1 as f32);
        let mut b = PathBuilder::new();
        match s {
            Shape::Rect { at, size, radius, .. } => {
                b.add_rrect(shape(Rect { x: at.0, y: at.1, w: size.0, h: size.1 }, *radius), None, None);
            }
            Shape::Polygon { points, .. } => {
                b.move_to(at(&points[0]));
                points[1..].iter().for_each(|p| {
                    b.line_to(at(p));
                });
                b.close();
            }
            Shape::Path { from, steps, .. } => {
                b.move_to(at(from));
                for step in steps {
                    match step {
                        Step::Line(p) => b.line_to(at(p)),
                        Step::Curve(p, q, e) => b.cubic_to(at(p), at(q), at(e)),
                    };
                }
            }
            Shape::Text { .. } | Shape::Look(_) => return,
        }
        let path = b.detach();
        let c = self.canvas();
        c.save();
        c.translate((from.0 as f32, from.1 as f32));
        c.scale((scale as f32, scale as f32));
        if let Some(k) = pen.fill {
            c.draw_path(&path, &paint(k));
        }
        let mut p = paint(pen.line);
        p.set_style(PaintStyle::Stroke).set_stroke_width(pen.wide as f32);
        if pen.dashed {
            p.set_path_effect(PathEffect::dash(&[4.0, 3.0], 0.0));
        }
        c.draw_path(&path, &p);
        c.restore();
    }

    fn words(&mut self, q: &Piece, down: f64) {
        #[allow(irrefutable_let_patterns)]
        let Line::Skia(Runs(runs)) = &q.line else { return };
        // Core Text puts a row of letters on the next whole pixel.
        let from = Point::new(q.x as f32, (q.base + down).ceil() as f32);
        let end = q.xs.last().copied().unwrap_or(q.x) as f32;
        let c = self.canvas();
        // A title has the three colours that lead.
        let colours = q.rainbow.then(|| {
            let k = lead().map(|k| Color4f::new(k.0 as f32 / 255.0, k.1 as f32 / 255.0, k.2 as f32 / 255.0, 1.0));
            let k = gradient::Gradient::new(gradient::Colors::new(&k, Some(&[0.0, 0.4, 0.8]), TileMode::Clamp, None), gradient::Interpolation::default());
            shaders::linear_gradient(((from.x, 0.0), (end, 0.0)), &k, None)
        });
        for r in runs {
            let mut p = paint([r.ink.0, r.ink.1, r.ink.2, 255].map(|v| v as f64 / 255.0));
            if let Some(k) = &colours {
                p.set_shader(k.clone());
            }
            c.draw_glyphs_at(&r.glyphs, r.at.as_slice(), from, &r.font, &p);
        }
    }
}

#[cfg(test)]
mod places {
    use super::*;

    /// Where each letter of the test pages stands, for tests/on_linux.py, which lays what 2 computers say beside each other.
    #[test]
    #[ignore = "it needs the free fonts: tests/on_linux.py"]
    fn write_them_down() {
        use std::fmt::Write;
        let (here, mut out) = (env!("CARGO_MANIFEST_DIR"), String::new());
        for f in ["words", "tables", "diagrams", "mark", "sequence", "pictures"] {
            let s = std::fs::read_to_string(format!("{here}/tests/looks/{f}.md")).unwrap();
            for width in [640, 960, 1520] {
                let mut p = Page::new(width, 2.0);
                p.skia = Some(Fonts::default());
                assert!(p.skia.as_ref().is_some_and(|f| f.free.len() == 11), "MD_FONTS has to name the folder of the 7 free fonts");
                p.dir = format!("{here}/tests/looks").into();
                p.show(&s, Eye { cursor: 0, insert: false, reads: true, shut: true }, &[]);
                for i in (0..s.len()).filter(|i| s.is_char_boundary(*i)) {
                    if let Some((_, r, _)) = p.find(i) {
                        writeln!(out, "{f} {width} {i} {:.2} {:.2} {:.2} {:.2}", r.x, r.y, r.w, r.h).unwrap();
                    }
                }
                for (from, to) in [(s.len() / 9, s.len() / 8), (s.len() / 4, s.len() / 2), (0, s.len())] {
                    let (from, to) = (s.floor_char_boundary(from), s.floor_char_boundary(to));
                    for (n, r) in p.rects(from, to).iter().enumerate() {
                        writeln!(out, "{f} {width} selected-{from}-{to}-{n} {:.2} {:.2} {:.2} {:.2}", r.x, r.y, r.w, r.h).unwrap();
                    }
                }
            }
        }
        std::fs::write(std::env::var("MD_PLACES").unwrap(), out).unwrap();
    }
}

/// They compare with Core Text, which only the Mac has.
#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// A text by both ways, as one line.
    fn both(text: &str, size: f64, st: Style) -> [Vec<f64>; 2] {
        let all: Vec<Letter> = text.char_indices().map(|(i, c)| (c, i, st)).collect();
        [None, Some(Fonts::default())].map(|how| {
            let mut p = Page::new(4000, 2.0);
            p.skia = how;
            p.measure(&all, size, 1e6, false, 0.0, 0.0, 40.0).remove(0).xs
        })
    }

    #[test]
    fn letters_stand_where_core_text_has_them() {
        for (text, code) in [("nnnnnnnnnn", false), ("nnnnnnnnnn", true), ("AVAVA To.", false), ("office waffle", false), ("e\u{301}te\u{301}", false), ("日本語 かな", false), ("مرحبا بكم 12", false), ("a 🇩🇪 b 👩‍👩‍👧 c", false), ("a\tb\tc", false), ("a\tb", true)] {
            for size in [24.0, 30.0, 68.0] {
                let [was, now] = both(text, size, Style { code, ..Style::default() });
                let far = was.iter().zip(&now).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
                println!("{text:?} {size}: at most {far:.2}\n  {was:.1?}\n  {now:.1?}");
            }
        }
    }

    const SAMPLE: &str = "# A title here\n\nPlain words with **bold ones**, `code` and [a link](#x) in an office.\n\n- an item\n\n| one | two |\n|---|---|\n| cell | more |\n\nA line that is long enough to go on in a second row, because this page is not wide and so the words of it break somewhere, and then once more in the third.\n\n\nA te\u{301}st, 日本語 words, مرحبا بكم here, 🇩🇪 a flag, 👩‍👩‍👧 three of them.\n\n```\na\tb\n```\n\nThe end";

    fn pages(s: &str, cursor: usize, width: usize) -> [Page; 2] {
        [None, Some(Fonts::default())].map(|how| {
            let mut p = Page::new(width, 2.0);
            p.skia = how;
            p.show(s, Eye { cursor, insert: false, reads: true, shut: true }, &[]);
            p
        })
    }

    #[test]
    fn the_cursor_stands_where_core_text_has_it() {
        let at = |w: &str, n: usize| SAMPLE.find(w).unwrap() + n;
        let [was, now] = pages(SAMPLE, 0, 1520);
        let broken = {
            let p = was.leaf(at("A line", 0)).unwrap();
            p.from + p.laid.rows[1].from
        };
        let places = [("start of a word", at("words", 0)), ("middle of a word", at("words", 2)), ("end of a word", at("words", 4)), ("bold", at("bold", 2)), ("code in a line", at("code", 1)), ("a link", at("a link", 3)), ("ffi, the i of it", at("ffi", 2)), ("a tab", at("\t", 0)),
            ("a title", at("title", 2)), ("a list", at("item", 1)), ("a cell of a table", at("more", 1)), ("before a break", broken - 2), ("after a break", broken), ("an empty line", at("third.", 7)), ("an accent of 2 signs", at("e\u{301}", 0)), ("Chinese", at("本", 0)), ("Arabic", at("حبا", 0)), ("a flag", at("🇩🇪", 0)), ("an emoji of several signs", at("👩", 0)), ("the end of the file", SAMPLE.len() - 1)];
        let mut bad = 0;
        for (name, place) in places {
            let (a, b) = (was.find(place), now.find(place));
            let good = match (&a, &b) {
                (Some(a), Some(b)) => a.0 == b.0 && a.2 == b.2 && (a.1.x - b.1.x).abs() <= 1.0 && (a.1.w - b.1.w).abs() <= 1.0 && (a.1.y - b.1.y).abs() <= 1.0,
                (None, None) => true,
                _ => false,
            };
            bad += !good as usize;
            println!("{} {name}: {a:.2?} and {b:.2?}", if good { "good" } else { "BAD " });
        }
        for (name, from, to) in [("inside 1 line", at("words", 1), at("bold", 2)), ("over 3 lines", at("A line", 3), at("third", 2)), ("over a table", at("one |", 0), at("more", 3))] {
            let (a, b) = (was.rects(from, to), now.rects(from, to));
            let good = a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h].iter().all(|v| v.abs() <= 1.0));
            bad += !good as usize;
            println!("{} selection {name}: {} boxes and {}{}", if good { "good" } else { "BAD " }, a.len(), b.len(), if good { String::new() } else { format!(" {a:.1?} {b:.1?}") });
        }
        assert!(bad == 0, "{bad} places are not where they were");
    }

    /// Each place of the pages that the looks are made from.
    #[test]
    fn all_places_of_the_looks() {
        let mut wrong = 0;
        for f in ["words", "tables", "diagrams", "mark", "sequence", "pictures"] {
            let s = std::fs::read_to_string(format!("{}/tests/looks/{f}.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
            for width in [640, 800, 960, 1120, 1280, 1440, 1520, 1680, 1840, 2000] {
                let [was, now] = pages(&s, 0, width);
                let (mut all, mut row, mut far, mut most) = (0, 0, 0, 0.0f64);
                for i in (0..s.len()).filter(|i| s.is_char_boundary(*i)) {
                    let (Some(a), Some(b)) = (was.find(i), now.find(i)) else { continue };
                    all += 1;
                    if a.0 != b.0 || (a.1.y - b.1.y).abs() > 1.0 {
                        row += 1;
                    } else {
                        far += ((a.1.x - b.1.x).abs() > 1.0) as usize;
                        most = most.max((a.1.x - b.1.x).abs());
                    }
                }
                wrong += row + (most > 5.0) as usize;
                println!("{f} {width}: {all} places, {row} in another row, {far} more than 1 pixel off, at most {most:.2}; {} rows and {}", was.row_count(), now.row_count());
            }
        }
        assert!(wrong == 0, "{wrong} places are in another row or column");
    }

    /// How long each way takes, in turns so that other work on the computer slows both alike. The quickest and the middle of 20.
    #[test]
    #[ignore = "it goes by the clock: make skia"]
    fn clock() {
        use std::time::Instant;
        let short = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/looks/words.md")).unwrap();
        let long = short.repeat(5000 / short.lines().count() + 1);
        let high = crate::term::ROWS * 33;
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        for (name, s) in [("short", &short), ("long", &long)] {
            let at = s.find("somewhere").unwrap();
            let typed = format!("{}x{}", &s[..at], &s[at..]);
            let eye = Eye { cursor: at, insert: true, reads: false, shut: true };
            let mut took: [[Vec<f64>; 3]; 2] = Default::default();
            // Kept from page to page, as Core Text keeps its own. A fresh start of the program is measured in tests/by_skia.py.
            let mut fonts = Some(Fonts::default());
            for round in 0..21 {
                for (way, took) in took.iter_mut().enumerate() {
                    let t = Instant::now();
                    let mut p = Page::new(1520, 2.0);
                    p.skia = if way == 1 { fonts.take() } else { None };
                    p.need = (2.0 * 1320.0, 1320.0);
                    p.show(s, eye, &[]);
                    std::hint::black_box(p.strip(0.0, 1320, &Over::default()));
                    took[0].push(ms(t));
                    let t = Instant::now();
                    p.show(&typed, eye, &[]);
                    std::hint::black_box(p.strip(0.0, high, &Over::default()));
                    took[1].push(ms(t));
                    let t = Instant::now();
                    std::hint::black_box(p.strip(1320.0, high, &Over::default()));
                    took[2].push(ms(t));
                    if round == 0 {
                        took.iter_mut().for_each(Vec::clear);
                    }
                    fonts = fonts.or(p.skia.take());
                }
            }
            for (i, what) in ["to open it", "1 key", "1 step of scrolling"].iter().enumerate() {
                let of = |way: usize| {
                    let mut v = took[way][i].clone();
                    v.sort_by(f64::total_cmp);
                    format!("{:.2} and {:.2} ms", v[0], v[10])
                };
                println!("{name} page, {} lines, {what}: Core Text {}, Skia {}", s.lines().count(), of(0), of(1));
            }
        }
    }

    /// Where the lines of a text end, by both ways. Code stands between two of the sign `.
    fn breaks(text: &str, width: f64) -> [Vec<String>; 2] {
        let (mut all, mut code): (Vec<Letter>, bool) = (vec![], false);
        for (i, c) in text.char_indices() {
            if c == '`' { code = !code } else { all.push((c, i, Style { code, ..Style::default() })) }
        }
        [None, Some(Fonts::default())].map(|how| {
            let mut p = Page::new(4000, 2.0);
            p.skia = how;
            let mut from = 0;
            p.measure(&all, 30.0, width, false, 0.0, 0.0, 40.0).iter().map(|q| { let n = q.offs.len(); from += n; all[from - n..from].iter().map(|t| t.0).collect() }).collect()
        })
    }

    #[test]
    fn lines_end_where_core_text_ends_them() {
        let texts = ["Something that takes many words to say, so that its cell has to wrap when the others want room too, and once more after that",
            "`/plots/someone/Gardens/north/rose-bed/GETTING-STARTED.md`; the plan: `/plots/someone/Gardens/north/rose-bed/.notes/002-water-pipes/learnings/drip_line_pressure.md` and `soil.md`",
            "`make -C /plots/someone/Gardens/north/rose-bed water`; the pump: `pump new --right -- /plots/someone/Gardens/north/tmp/target/release/pump`",
            "averyveryverylongnamewithnoplacetobreakitatall and then `a_name_of_many_words_with_only_underscores_in_it.and.dots.py` ends", "`C-a s` or `C-s`, `d02`, `d12`, `w02`",
            "See https://example.com/a/long/address?with=things&and=more#here, (in brackets) \"quoted\" and it's 1,000.50 or 20% of $5; well-known e.g. this/that", "日本語の長い文章はどこでも折り返せます。次の行、そして words とまた日本語。", "one line\u{2028}two line and more of it\u{2029}three\u{b}four\u{c}five\u{85}six\rseven", "🇩🇪 a flag 👩‍👩‍👧 three e\u{301}te\u{301} naïve — dash – dash … dots"];
        let (mut all, mut other) = (0, 0);
        for text in texts {
            let mut shown = 0;
            for width in (60..1400).step_by(7) {
                let [was, now] = breaks(text, width as f64);
                all += 1;
                if was != now {
                    other += 1;
                    shown += 1;
                    let i = was.iter().zip(&now).position(|(a, b)| a != b).unwrap_or(0);
                    if shown <= 6 { println!("BREAK {width}: {:?} and {:?}", &was[i..(i + 2).min(was.len())], &now[i.min(now.len())..(i + 2).min(now.len())]) }
                }
            }
            println!("BREAKS {shown} differ: {:.40}", text);
        }
        println!("{other} of {all} differ");
        assert!(other == 0, "{other} of {all} texts break at another place");
    }
}
