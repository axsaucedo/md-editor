// What the page has from the Mac itself: Core Text measures its letters and Core Graphics draws it. Elsewhere Skia does both.
use super::*;
use micro_mermaid::{Point, Shape, Step};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use std::cell::RefCell;
use std::ptr;
use std::time::{Duration, Instant};

pub type Text = CFRetained<CTLine>;
pub type Image = CFRetained<CGImage>;
#[cfg(feature = "skia")]
pub type Font = CFRetained<CTFont>;

/// What is made once for a page.
pub struct Kept {
    fonts: HashMap<(u32, bool, bool, bool), CFRetained<CTFont>>,
    space: CFRetained<CGColorSpace>,
}

impl Default for Kept {
    fn default() -> Kept {
        Kept { fonts: HashMap::new(), space: CGColorSpace::new_device_rgb().expect("a space of colours") }
    }
}

pub fn size(i: &Image) -> (f64, f64) {
    (CGImage::width(Some(i)) as f64, CGImage::height(Some(i)) as f64)
}

/// A picture from what its file has in it.
pub fn picture(data: &[u8]) -> Option<Image> {
    // SAFETY: the data is copied, and there are no options.
    unsafe { objc2_image_io::CGImageSource::with_data(&CFData::from_bytes(data), None)?.image_at_index(0, None) }
}

/// A GIF that moves. Only the picture that shows now is kept.
pub struct Moves {
    source: CFRetained<objc2_image_io::CGImageSource>,
    /// When each of its pictures ends, in seconds from the first.
    ends: Vec<f64>,
    began: Instant,
    shows: RefCell<Shows>,
}

/// The picture of a GIF that shows now, since when, and how long it took to get it.
struct Shows {
    i: usize,
    image: Image,
    since: Instant,
    cost: f64,
}

/// A GIF with more than 1 picture, if it isn't so large that each of them would take long.
pub fn moves(data: &[u8]) -> Option<Moves> {
    // SAFETY: the data is copied, there are no options, and the keys name a dictionary and a number in it.
    unsafe {
        let source = objc2_image_io::CGImageSource::with_data(&CFData::from_bytes(data), None).filter(|s| data.starts_with(b"GIF8") && s.count() > 1)?;
        let (mut end, mut ends) = (0.0, vec![]);
        for i in 0..source.count() {
            let long = source.properties_at_index(i, None).and_then(|all| {
                let gif = all.value(ptr::from_ref(objc2_image_io::kCGImagePropertyGIFDictionary).cast()).cast::<CFDictionary>().as_ref()?;
                gif.value(ptr::from_ref(objc2_image_io::kCGImagePropertyGIFDelayTime).cast()).cast::<CFNumber>().as_ref()?.as_f64()
            });
            // No more than 20 in a second.
            end += long.unwrap_or(0.1).max(0.05);
            ends.push(end);
        }
        let image = source.image_at_index(0, None).filter(|i| size(i).0 * size(i).1 <= 16e6)?;
        let now = Instant::now();
        Some(Moves { source, ends, began: now, shows: RefCell::new(Shows { i: 0, image, since: now, cost: 0.0 }) })
    }
}

impl Moves {
    /// Which of its pictures shows now, and for how many seconds more. A large one leaves some out, so that the keys stay quick.
    pub fn now(&self) -> (usize, f64) {
        let at = self.began.elapsed().as_secs_f64() % self.ends[self.ends.len() - 1];
        let i = self.ends.partition_point(|e| *e <= at).min(self.ends.len() - 1);
        let s = self.shows.borrow();
        let rest = 10.0 * s.cost - s.since.elapsed().as_secs_f64();
        if i != s.i && rest > 0.0 { (s.i, rest) } else { (i, self.ends[i] - at) }
    }

    pub fn image(&self) -> Image {
        let (i, mut s) = (self.now().0, self.shows.borrow_mut());
        if s.i != i {
            let from = Instant::now();
            // SAFETY: one of its pictures, and there are no options. Its pixels are read only when it is drawn, so it is drawn once here.
            if let Some(image) = unsafe { self.source.image_at_index(i, None) } {
                s.image = drawn(&image).unwrap_or(image);
            }
            (s.i, s.cost, s.since) = (i, from.elapsed().as_secs_f64(), Instant::now());
        }
        s.image.clone()
    }
}

/// The same picture with its pixels ready.
fn drawn(i: &Image) -> Option<Image> {
    let (w, h) = size(i);
    let space = CGColorSpace::new_device_rgb()?;
    // SAFETY: the context has its own memory.
    let ctx = unsafe { CGBitmapContextCreate(ptr::null_mut(), w as usize, h as usize, 8, 0, Some(&space), CGImageAlphaInfo::PremultipliedLast.0) }?;
    CGContext::draw_image(Some(&ctx), CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w, height: h } }, Some(i));
    CGBitmapContextCreateImage(Some(&ctx))
}

/// Where the first tag of an SVG begins, behind what may stand before it, and where its end is.
fn root(text: &str) -> Option<(usize, usize)> {
    let mut at = 0;
    loop {
        at += text[at..].find('<')?;
        let rest = &text[at..];
        // Each part is read once, since a page may come from a stranger.
        at += if rest.starts_with("<!--") {
            rest.find("-->")? + 3
        } else if rest.starts_with("<?") {
            rest.find("?>")? + 2
        } else if rest.starts_with("<!") {
            let end = rest.find(['[', '>'])?;
            if rest[end..].starts_with('>') { end + 1 } else { rest.match_indices(']').find(|(i, _)| rest[i + 1..].trim_start().starts_with('>'))?.0 + 1 }
        } else if rest.starts_with("<svg") {
            break;
        } else {
            return None;
        };
    }
    let mut quote = None;
    let to = text[at..].find(|c| {
        match quote {
            Some(q) if q == c => quote = None,
            None if matches!(c, '"' | '\'') => quote = Some(c),
            _ => {}
        }
        c == '>' && quote.is_none()
    })?;
    Some((at, at + to))
}

/// What an attribute says, which is taken out of the head of an SVG.
fn take(head: &mut String, name: &str) -> Option<String> {
    let from = head.find(&format!(" {name}="))?;
    let at = from + name.len() + 2;
    let quote = head[at..].chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let to = at + 1 + head[at + 1..].find(quote)?;
    let says = head[at + 1..to].to_string();
    head.replace_range(from..=to, "");
    Some(says)
}

/// An SVG as a PNG, drawn by the Mac's own sips so large that it is sharp at that many pixels for each of its dots. One that
/// takes longer than most is not worth a page that stands still.
pub fn svg(data: &[u8], u: f64, most: Duration) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(data).ok()?;
    let (from, to) = root(text)?;
    let mut head = text[from..to].split_whitespace().collect::<Vec<_>>().join(" ").replace(" =", "=").replace("= ", "=");
    let (width, height) = (take(&mut head, "width"), take(&mut head, "height"));
    let view = take(&mut head, "viewBox");
    // A size in the style would go before the one that it gets here.
    let style = take(&mut head, "style").unwrap_or_default();
    let style: Vec<&str> = style.split(';').filter(|s| !s.split_once(':').is_some_and(|(k, _)| matches!(k.trim(), "width" | "height"))).collect();
    let style = style.join(";").replace('"', "'");
    let number = |v: &String| v.trim_end_matches("px").parse::<f64>().ok().filter(|v| *v > 0.0);
    let sides = || {
        let v: Vec<f64> = view.as_ref()?.split([' ', ',']).filter_map(|n| n.parse().ok()).collect();
        (v.len() == 4 && v[2] > 0.0 && v[3] > 0.0).then(|| (v[2], v[3]))
    };
    let (w, h) = width.as_ref().and_then(number).zip(height.as_ref().and_then(number)).or_else(sides)?;
    let k = u.min(4000.0 / w.max(h));
    let view = view.unwrap_or(format!("0 0 {w} {h}"));
    let end = if head.ends_with('/') { return None } else { &text[to..] };
    let whole = format!("{}{head} style=\"{style}\" width=\"{}\" height=\"{}\" viewBox=\"{view}\"{end}", &text[..from], w * k, h * k);
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let at = std::env::temp_dir().join(format!("phantom-markdown-svg-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&at);
    std::fs::create_dir(&at).ok()?;
    let (svg, png) = (at.join("a.svg"), at.join("a.png"));
    let drawn = std::fs::write(&svg, whole).ok().and_then(|()| {
        let none = std::process::Stdio::null;
        let mut sips = std::process::Command::new("/usr/bin/sips").args(["-s", "format", "png"]).arg(&svg).arg("--out").arg(&png).stdin(none()).stdout(none()).stderr(none()).spawn().ok()?;
        let until = Instant::now() + most;
        while Instant::now() < until {
            if let Some(end) = sips.try_wait().ok()? {
                return end.success().then(|| std::fs::read(&png).ok())?;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = sips.kill();
        let _ = sips.wait();
        None
    });
    let _ = std::fs::remove_dir_all(&at);
    drawn
}

/// A PNG of the pixels of a page.
pub fn png(mut px: Vec<u8>, w: usize, h: usize) -> Option<Vec<u8>> {
    let space = CGColorSpace::new_device_rgb()?;
    let data = CFMutableData::new(None, 0)?;
    // SAFETY: the context reads px, which is that large and lives longer, and the rest are plain calls.
    unsafe {
        let ctx = CGBitmapContextCreate(px.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?;
        let image = CGBitmapContextCreateImage(Some(&ctx))?;
        let to = objc2_image_io::CGImageDestination::with_data(&data, &CFString::from_static_str("public.png"), 1, None)?;
        to.add_image(&image, None);
        to.finalize().then(|| data.to_vec())
    }
}

/// The pixels of a picture, how wide it is and how high.
pub fn pixels(file: &str) -> Option<(Vec<u8>, usize, usize)> {
    let (space, image) = (CGColorSpace::new_device_rgb()?, picture(&std::fs::read(file).ok()?)?);
    let (w, h) = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
    let mut px = vec![0u8; w * h * 4];
    // SAFETY: the context writes into px, which is that large and lives longer.
    let ctx = unsafe { CGBitmapContextCreate(px.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0) }?;
    CGContext::draw_image(Some(&ctx), CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w as f64, height: h as f64 } }, Some(&image));
    Some((px, w, h))
}

/// Told of each place between letters: how far along, at which unit, and whether that is where it begins.
type Caret<'a> = block2::DynBlock<dyn Fn(f64, isize, u8, ptr::NonNull<u8>) + 'a>;

/// Where each letter of a line begins, and where the last one ends. Core Text walks the whole line for one letter, so it is
/// asked for all of them at once, and by itself only for those that share a sign with the one before.
fn carets(line: &CTLine, units: &[isize], end: isize) -> Vec<f64> {
    let known = std::cell::RefCell::new(HashMap::new());
    // A bool of C is a byte, and that a closure can take.
    let each = block2::StackBlock::new(|x: f64, at: isize, leads: u8, _: ptr::NonNull<u8>| {
        if leads != 0 {
            known.borrow_mut().entry(at).or_insert(x);
        }
    });
    // SAFETY: the block takes what Core Text gives it, is called before this returns, and an index beyond the line is allowed.
    unsafe {
        let block: &Caret = &each;
        line.enumerate_caret_offsets(&*ptr::from_ref(block).cast());
        let known = known.borrow();
        let one = |at: isize| line.offset_for_string_index(at, ptr::null_mut());
        units.iter().map(|at| known.get(at).copied().unwrap_or_else(|| one(*at))).chain([one(end)]).collect()
    }
}

impl Page {
    pub(super) fn font(&mut self, size: f64, s: Style) -> CFRetained<CTFont> {
        let mono = s.code || s.mark;
        let (bold, italic) = (s.bold && !s.mark, s.italic && !s.mark);
        let key = ((size * 10.0) as u32, bold, italic, mono);
        if let Some(f) = self.apple.fonts.get(&key) {
            return f.clone();
        }
        let mut t = CTFontSymbolicTraits::empty();
        t.set(CTFontSymbolicTraits::TraitBold, bold);
        t.set(CTFontSymbolicTraits::TraitItalic, italic);
        // SAFETY: plain calls with valid arguments; a null matrix is none.
        let f = unsafe {
            let plain = if mono {
                CTFont::with_name(&CFString::from_static_str("Menlo"), size * 0.84, ptr::null())
            } else {
                CTFont::new_ui_font_for_language(CTFontUIFontType::System, size, None).unwrap_or_else(|| CTFont::with_name(&CFString::from_static_str("Helvetica Neue"), size, ptr::null()))
            };
            let all = CTFontSymbolicTraits::TraitBold | CTFontSymbolicTraits::TraitItalic;
            if bold || italic { plain.copy_with_symbolic_traits(0.0, ptr::null(), t, all).unwrap_or(plain) } else { plain }
        };
        self.apple.fonts.insert(key, f.clone());
        f
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn measure_by_core_text(&mut self, text: &[Letter], size: f64, width: f64, hard: bool, x: f64, y: f64, height: f64) -> Vec<Piece> {
        let all: String = text.iter().map(|t| t.0).collect();
        let Some(s) = CFMutableAttributedString::new(None, 0) else { return vec![] };
        // Core Text counts in units of UTF-16.
        let mut units: Vec<isize> = vec![];
        let mut n = 0;
        for t in text {
            units.push(n);
            n += t.0.len_utf16() as isize;
        }
        units.push(n);
        // SAFETY: every range is inside the string, and each attribute has the type its name asks for.
        unsafe {
            CFMutableAttributedString::replace_string(Some(&s), CFRange { location: 0, length: 0 }, Some(&CFString::from_str(&all)));
            let mut i = 0;
            while i < text.len() {
                let st = text[i].2;
                let count = text[i..].iter().take_while(|t| t.2 == st).count();
                let range = CFRange { location: units[i], length: units[i + count] - units[i] };
                let ink = ink(st, hard);
                let colour = CGColor::new_generic_rgb(ink.0 as f64 / 255.0, ink.1 as f64 / 255.0, ink.2 as f64 / 255.0, 1.0);
                // A mark is as large as those of the text around it, but not as large as a title.
                let font = self.font(if st.mark { size.min(SIZE * self.u) } else { size }, st);
                let set = |k: &CFString, v: &CFType| CFMutableAttributedString::set_attribute(Some(&s), range, Some(k), Some(v));
                set(kCTFontAttributeName, &font);
                set(kCTForegroundColorAttributeName, &colour);
                if st.code && !st.mark && !hard {
                    let (before, after) = (CFNumber::new_f64(3.5 * self.u), CFNumber::new_f64(3.0 * self.u));
                    for (at, kern) in [(range.location - 1, &before), (range.location + range.length - 1, &after)] {
                        if at >= 0 {
                            CFMutableAttributedString::set_attribute(Some(&s), CFRange { location: at, length: 1 }, Some(kCTKernAttributeName), Some(kern));
                        }
                    }
                }
                i += count;
            }
            let setter = CTTypesetter::with_attributed_string(&s);
            let (mut c, mut out) = (0, vec![]);
            while c < text.len() {
                let at = units[c];
                let mut len = if hard { setter.suggest_cluster_break(at, width) } else { setter.suggest_line_break(at, width) };
                len = len.clamp(1, n - at);
                let mut to = c + units[c..text.len()].iter().take_while(|x| **x < at + len).count();
                let fits = to;
                to = cut(text, c, to, hard);
                if to < fits {
                    len = units[to] - at;
                }
                let ct = setter.line(CFRange { location: at, length: len });
                let (mut up, mut down, mut lead) = (0.0, 0.0, 0.0);
                ct.typographic_bounds(&mut up, &mut down, &mut lead);
                let xs = carets(&ct, &units[c..to], at + len).into_iter().map(|v| x + v).collect();
                out.push(Piece { line: Line::Apple(ct), x, base: y + (height + up - down) / 2.0, offs: text[c..to].iter().map(|t| t.1).collect(), xs, rainbow: false });
                c = to;
            }
            out
        }
    }

    pub(super) fn brush_of_core_graphics<'a>(&'a self, px: &'a mut [u8], w: usize, high: usize) -> Option<Box<dyn Brush + 'a>> {
        // SAFETY: the context writes into px, which is that large and lives longer.
        let ctx = unsafe { CGBitmapContextCreate(px.as_mut_ptr().cast(), w, high, 8, w * 4, Some(&self.apple.space), CGImageAlphaInfo::PremultipliedLast.0) }?;
        Some(Box::new(Apple { ctx, h: high as f64, space: &self.apple.space }))
    }
}

/// Core Graphics, which counts from the bottom.
struct Apple<'a> {
    ctx: CFRetained<CGContext>,
    h: f64,
    space: &'a CGColorSpace,
}

impl Apple<'_> {
    fn path(&self, r: Rect, round: f64) {
        let r = CGRect { origin: CGPoint { x: r.x, y: self.h - r.y - r.h }, size: CGSize { width: r.w, height: r.h } };
        let round = round.min(r.size.width / 2.0).min(r.size.height / 2.0).max(0.0);
        // SAFETY: no transform.
        let p = unsafe { CGPath::with_rounded_rect(r, round, round, ptr::null()) };
        CGContext::begin_path(Some(&self.ctx));
        CGContext::add_path(Some(&self.ctx), Some(&p));
    }
}

impl Brush for Apple<'_> {
    fn fill(&mut self, r: Rect, [red, green, blue, a]: [f64; 4], round: f64) {
        CGContext::set_rgb_fill_color(Some(&self.ctx), red, green, blue, a);
        self.path(r, round);
        CGContext::fill_path(Some(&self.ctx));
    }

    fn frame(&mut self, r: Rect, [red, green, blue, a]: [f64; 4], wide: f64, round: f64) {
        CGContext::set_rgb_stroke_color(Some(&self.ctx), red, green, blue, a);
        CGContext::set_line_width(Some(&self.ctx), wide);
        self.path(r, round);
        CGContext::stroke_path(Some(&self.ctx));
    }

    fn image(&mut self, i: &Picture, r: Rect) {
        let now = if let Picture::Moves(m) = i { &Picture::Apple(m.image()) } else { i };
        match now {
            Picture::Moves(_) => {}
            Picture::Apple(i) => {
                let at = CGRect { origin: CGPoint { x: r.x, y: self.h - r.y - r.h }, size: CGSize { width: r.w, height: r.h } };
                CGContext::draw_image(Some(&self.ctx), at, Some(i));
            }
            #[cfg(feature = "skia")]
            Picture::Skia(_) => {}
        }
    }

    fn shape(&mut self, shape: &micro_mermaid::Shape, from: (f64, f64), scale: f64, look: picture::Pen) {
        let c = Some(&*self.ctx);
        CGContext::save_g_state(c);
        // The engine counts from the top.
        CGContext::translate_ctm(c, from.0, self.h - from.1);
        CGContext::scale_ctm(c, scale, -scale);
        draw_shape(&self.ctx, shape, look);
        CGContext::restore_g_state(c);
    }

    fn words(&mut self, q: &Piece, down: f64) {
        #[cfg(feature = "skia")]
        let Line::Apple(ct) = &q.line else { return };
        #[cfg(not(feature = "skia"))]
        let Line::Apple(ct) = &q.line;
        let (c, ctx) = (Some(&*self.ctx), &*self.ctx);
        let place = || CGContext::set_text_position(c, q.x, self.h - (q.base + down));
        if !q.rainbow {
            place();
            // SAFETY: a line and a context, both alive.
            return unsafe { ct.draw(ctx) };
        }
        let k: Vec<f64> = lead().iter().flat_map(|c| [c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0, 1.0]).collect();
        let at = [0.0, 0.4, 0.8];
        // SAFETY: three colours of four numbers, and three places.
        let g = unsafe { CGGradient::with_color_components(Some(self.space), k.as_ptr(), at.as_ptr(), 3) };
        let all = CGGradientDrawingOptions::DrawsBeforeStartLocation | CGGradientDrawingOptions::DrawsAfterEndLocation;
        let end = q.xs.last().copied().unwrap_or(q.x);
        // Each font of the line by itself: a second clip leaves only what lies in the first one too, which is nothing.
        // SAFETY: a line has runs, and the font of a run is a CTFont that lives as long as the run.
        let runs = unsafe { CFRetained::cast_unchecked::<CFArray<CTRun>>(ct.glyph_runs()) };
        for run in runs.iter() {
            let whole = CFRange { location: 0, length: 0 };
            let font = unsafe { run.attributes().value(ptr::from_ref(kCTFontAttributeName).cast()).cast::<CTFont>().as_ref() };
            CGContext::save_g_state(c);
            place();
            // An emoji is a picture, which makes no clip and has colours of its own.
            if font.is_some_and(|f| unsafe { f.symbolic_traits() }.contains(CTFontSymbolicTraits::TraitColorGlyphs)) {
                unsafe { run.draw(ctx, whole) };
            } else {
                CGContext::set_text_drawing_mode(c, CGTextDrawingMode::Clip);
                unsafe { run.draw(ctx, whole) };
                CGContext::draw_linear_gradient(c, g.as_deref(), CGPoint { x: q.x, y: 0.0 }, CGPoint { x: end, y: 0.0 }, all);
            }
            CGContext::restore_g_state(c);
        }
    }
}

/// By Core Graphics, which already counts as the engine does.
fn draw_shape(ctx: &CGContext, shape: &Shape, pen: picture::Pen) {
    let c = Some(ctx);
    match shape {
        Shape::Rect { at, size, radius, .. } => {
            let r = CGRect { origin: CGPoint { x: at.0, y: at.1 }, size: CGSize { width: size.0, height: size.1 } };
            let round = radius.min(size.0 / 2.0).min(size.1 / 2.0).max(0.0);
            CGContext::begin_path(c);
            // SAFETY: no transform.
            let path = unsafe { CGPath::with_rounded_rect(r, round, round, ptr::null()) };
            CGContext::add_path(c, Some(&path));
        }
        Shape::Polygon { points, .. } => {
            let go = |p: &Point| CGContext::add_line_to_point(c, p.0, p.1);
            CGContext::move_to_point(c, points[0].0, points[0].1);
            points[1..].iter().for_each(go);
            CGContext::close_path(c);
        }
        Shape::Path { from, steps, .. } => {
            CGContext::move_to_point(c, from.0, from.1);
            for step in steps {
                match *step {
                    Step::Line(p) => CGContext::add_line_to_point(c, p.0, p.1),
                    Step::Curve(a, b, e) => CGContext::add_curve_to_point(c, a.0, a.1, b.0, b.1, e.0, e.1),
                }
            }
        }
        Shape::Text { .. } | Shape::Look(_) => return,
    }
    if let Some([r, g, b, a]) = pen.fill {
        CGContext::set_rgb_fill_color(c, r, g, b, a);
    }
    let [r, g, b, a] = pen.line;
    CGContext::set_rgb_stroke_color(c, r, g, b, a);
    CGContext::set_line_width(c, pen.wide);
    let dash = [4.0, 3.0];
    // SAFETY: two numbers, or none.
    unsafe { CGContext::set_line_dash(c, 0.0, dash.as_ptr(), if pen.dashed { 2 } else { 0 }) };
    CGContext::draw_path(c, if pen.fill.is_some() { CGPathDrawingMode::FillStroke } else { CGPathDrawingMode::Stroke });
}

/// The name of the font that has what is one letter to a reader and that the font of its text does not have, and that font.
#[cfg(feature = "skia")]
pub fn other(font: &Font, name: &str, letter: &str) -> (String, Font) {
    let text = CFString::from_str(letter);
    // SAFETY: the range is the whole text.
    let font = unsafe { font.for_string(&text, CFRange { location: 0, length: letter.encode_utf16().count() as isize }) };
    // SAFETY: a font that is alive.
    (format!("{} for {name}", unsafe { font.post_script_name() }), font)
}

#[cfg(feature = "skia")]
/// How wide Core Text sets a text in a font.
pub fn wide(font: &CTFont, text: &str) -> f64 {
    let Some(s) = CFMutableAttributedString::new(None, 0) else { return 0.0 };
    // SAFETY: the range is the whole text, and the attribute is a font.
    unsafe {
        CFMutableAttributedString::replace_string(Some(&s), CFRange { location: 0, length: 0 }, Some(&CFString::from_str(text)));
        let all = CFRange { location: 0, length: text.encode_utf16().count() as isize };
        CFMutableAttributedString::set_attribute(Some(&s), all, Some(kCTFontAttributeName), Some(font));
        CTLine::with_attributed_string(&s).typographic_bounds(ptr::null_mut(), ptr::null_mut(), ptr::null_mut())
    }
}

#[cfg(feature = "skia")]
pub fn raw(font: &Font) -> *const std::ffi::c_void {
    ptr::from_ref::<CTFont>(font).cast()
}

#[cfg(feature = "skia")]
pub fn height(font: &Font) -> f64 {
    // SAFETY: a font that is alive.
    unsafe { font.size() }
}
