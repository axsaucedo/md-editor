// Pictures and diagrams on the page. Both stand in place of the text that asks for them, as long as nobody types in it.
// The diagrams come from micro-mermaid, our own engine, which gives shapes and words with their places. How
// they look is said here.
use super::*;
use micro_mermaid::{Drawing, Face, Look, Point, Role, Shape, Step, Stroke};
use std::cell::RefCell;
use std::path::PathBuf;

/// The size of the words in a diagram at its full size.
const LETTERS: f64 = 14.0;
/// The least share of its size that a diagram is drawn at, so that one can read it. A wider one is moved sideways.
const LEAST: f64 = 0.65;

/// A diagram on the page: where its left top corner is, and how many pixels one of its numbers has.
pub struct Diagram {
    shapes: Vec<Shape>,
    x: f64,
    pub(super) y: f64,
    scale: f64,
}

pub(super) fn words(text: &str, face: Face, ink: Option<Rgb>) -> Vec<Letter> {
    let st = Style { bold: face == Face::Bold, italic: face == Face::Italic, ink, ..Style::default() };
    text.chars().map(|c| (c, 0, st)).collect()
}

/// What it is filled with, its line, its words: what the author asked for, or as the page has it.
fn colours(role: Role, look: Look) -> (Option<Rgb>, Rgb, Rgb) {
    const BORDER: Rgb = (107, 92, 150);
    let own = match role {
        Role::Node => (Some((27, 21, 48)), BORDER, INK),
        Role::Group => (Some((16, 13, 27)), BORDER, (255, 255, 255)),
        Role::Note => (Some(LINE), BORDER, INK),
        Role::Frame => (None, BORDER, (183, 178, 200)),
        Role::Edge => (Some(DIM), DIM, INK),
        // Also to be seen on the colour of what is selected.
        Role::Life => (None, (84, 72, 120), INK),
    };
    let line = look.line.unwrap_or(own.1);
    // A head and a dot are filled with the colour of their line.
    (if role == Role::Edge { Some(line) } else { look.fill.or(own.0) }, line, look.words.unwrap_or(own.2))
}

/// The most that is read of a picture, in bytes.
const MOST: u64 = 20 << 20;

impl Page {
    /// The file of a picture that a page may have: a plain one of a known kind, and not too large.
    fn image(&self, leads: &str) -> Option<PathBuf> {
        let f = self.dir.join(leads.replace("%20", " ")).canonicalize().ok()?;
        let known = f.extension().is_some_and(|e| ["png", "jpg", "jpeg", "gif", "webp", "heic", "tiff", "bmp"].iter().any(|k| e.eq_ignore_ascii_case(k)));
        (known && f.metadata().is_ok_and(|m| m.is_file() && m.len() <= MOST)).then_some(f)
    }

    /// Whether a picture is not in the folder of the page or below it, and nobody has asked for it yet.
    pub fn elsewhere(&self, leads: &str) -> bool {
        let home = self.dir.canonicalize().unwrap_or_default();
        self.image(leads).is_some_and(|f| !f.starts_with(home)) && !self.allowed.iter().any(|a| a == leads)
    }

    pub(super) fn file(&self, leads: &str) -> Option<PathBuf> {
        self.image(leads).filter(|_| !self.elsewhere(leads))
    }

    /// The pictures of a paragraph that has nothing else, one under the other. Not if one of them is not there.
    pub(super) fn lay_pictures(&mut self, l: &Leaf, right: f64, out: &mut Laid) -> bool {
        let mut y = 0.0;
        for leads in &l.pictures {
            let Some(image) = self.file(leads).and_then(|f| self.load(f)) else {
                out.ground.clear();
                return false;
            };
            let (w, h) = image.size();
            let k = ((right - l.x) / w).min(self.u);
            out.ground.push(Deco::Image(image, Rect { x: l.x, y, w: w * k, h: h * k }));
            y += h * k + 8.0 * self.u;
        }
        self.stands(l, y, out);
        true
    }

    /// A picture from its file, read once as long as that does not change.
    fn load(&mut self, f: PathBuf) -> Option<Picture> {
        let key = (f.clone(), f.metadata().ok()?.modified().ok()?);
        if let Some(i) = self.images.get(&key) {
            return Some(i.clone());
        }
        let data = std::fs::read(f).ok()?;
        #[cfg(feature = "skia")]
        if self.skia.is_some() {
            let image = Picture::Skia(skia::picture(&data)?);
            self.images.insert(key, image.clone());
            return Some(image);
        }
        // SAFETY: the data is copied, and there are no options.
        let image = unsafe { objc2_image_io::CGImageSource::with_data(&CFData::from_bytes(&data), None)?.image_at_index(0, None) }?;
        let image = Picture::Apple(image);
        self.images.insert(key, image.clone());
        Some(image)
    }

    /// Under the source that one types in, what it draws.
    pub(super) fn below(&mut self, s: &str, l: &Leaf, out: &mut Laid) {
        let mut d = Laid { rows: vec![], ground: vec![], bullet: None, task: false, bare: false, said: vec![], boxes: vec![], words: vec![], told: vec![], drawn: false, room: 0.0, height: 0.0 };
        let right = self.right();
        if !if mermaid(l) { self.lay_diagram(s, l, right, &mut d) } else { self.lay_pictures(l, right, &mut d) } {
            d.height = d.words.last().map_or(0.0, |p| p.base + 9.0 * self.u);
        }
        let y = out.height + 8.0 * self.u;
        for g in &mut d.ground {
            match g {
                Deco::Fill(r, ..) | Deco::Frame(r, ..) | Deco::Image(_, r) => r.y += y,
                Deco::Diagram(d) => d.y += y,
            }
        }
        d.words.iter_mut().for_each(|p| p.base += y);
        out.ground.extend(d.ground);
        out.words.extend(d.words);
        out.height = y + d.height;
    }

    /// The whole of it is one row of the page.
    fn stands(&self, l: &Leaf, height: f64, out: &mut Laid) {
        out.rows.push(Row { y: 0.0, h: height, x: l.x, from: 0, to: l.to - l.from, pieces: vec![], margin: 0 });
        (out.height, out.drawn) = (height, true);
    }

    /// Small words that are not in the file, from a height on. Says where they end.
    pub(super) fn small(&mut self, says: &str, ink: Rgb, x: f64, right: f64, mut y: f64, out: &mut Laid) -> f64 {
        let high = 17.0 * self.u;
        out.told.push((x, y + high / 2.0, says.into()));
        for (i, mut p) in self.measure(&words(says, Face::Plain, Some(ink)), 12.0 * self.u, right - x, false, x, y, high).into_iter().enumerate() {
            p.base += i as f64 * high;
            y += high;
            out.words.push(p);
        }
        y
    }

    /// A block of Mermaid as a diagram. If it cannot be drawn its text is shown, with the reason over it.
    pub(super) fn lay_diagram(&mut self, s: &str, l: &Leaf, right: f64, out: &mut Laid) -> bool {
        match self.diagram(s, l, right, out) {
            Ok(()) => true,
            Err(why) => {
                self.small(&format!("not drawn: {why}"), (255, 190, 120), l.x, right, 0.0, out);
                false
            }
        }
    }

    fn diagram(&mut self, s: &str, l: &Leaf, right: f64, out: &mut Laid) -> Result<(), String> {
        let (u, x) = (self.u, l.x);
        let fence = s[..l.from].matches('\n').count() + 1;
        let lines: Vec<&str> = s[l.from..l.to].split('\n').collect();
        let last = lines.len() - matches!(l.kind, Kind::Code { closed: true, .. }) as usize;
        let source: Vec<&str> = lines[1.min(last)..last].iter().map(|t| if l.bars.is_empty() { *t } else { t.trim_start_matches([' ', '>']) }).collect();
        let ruler = RefCell::new(&mut *self);
        let measure = |text: &str, face| {
            let l = ruler.borrow_mut().measure(&words(text, face, None), LETTERS * u, 1e6, false, 0.0, 0.0, 0.0);
            // The base of a line with no height is as far under the middle as its letters are higher above it than below.
            l.first().map_or((0.0, LETTERS), |l| (l.xs.last().unwrap_or(&0.0) / u, LETTERS * 1.2))
        };
        // A fault in the engine costs this block, and not the page. It is not printed either, since that would go over the page.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| micro_mermaid::draw(&source.join("\n"), (right - x) / u - 2.0, &measure)));
        std::panic::set_hook(hook);
        let Drawing { size, shapes, left_out } = drawn.map_err(|_| "a fault in what draws diagrams".to_string())?.map_err(|e| format!("line {}: {}", fence + e.line, e.text))?;
        // A line on the border is half outside.
        let (w, h) = (size.0 + 2.0, size.1 + 2.0);
        let fits = ((right - x) / (w * u)).min(1.0);
        if self.printed && fits < LEAST {
            return Err("it is too wide for this page".into());
        }
        let scale = u * fits.max(LEAST);
        out.room = if fits < LEAST { x + w * scale - right } else { 0.0 };
        let moved = self.slid.get(&l.from).map_or(0.0, |by| by.min(out.room));
        let left = if out.room > 0.0 { x - moved } else { (x + (right - x - w * scale) / 2.0).round() };
        let mut look = Look::default();
        for shape in &shapes {
            match shape {
                Shape::Look(l) => look = *l,
                Shape::Text { middle, text, face, role } => {
                    let (x, y) = (left + (middle.0 + 1.0) * scale, (middle.1 + 1.0) * scale);
                    out.told.push((x, y, text.clone()));
                    for mut p in self.measure(&words(text, *face, Some(colours(*role, look).2)), LETTERS * scale, 1e6, false, 0.0, y, 0.0) {
                        p.x = x - p.xs.last().unwrap_or(&0.0) / 2.0;
                        out.words.push(p);
                    }
                }
                _ => {}
            }
        }
        out.ground.push(Deco::Diagram(Diagram { shapes, x: left, y: 0.0, scale }));
        // Said in one line: what is the same for several lines once.
        let mut under: Vec<(String, String)> = vec![];
        for e in &left_out {
            let line = (fence + e.line).to_string();
            match under.iter_mut().find(|l| l.0 == e.text) {
                Some(l) => l.1 += &format!(", {line}"),
                None => under.push((e.text.clone(), line)),
            }
        }
        let more = under.len().saturating_sub(3);
        let mut says: Vec<String> = under.iter().take(3).map(|(text, line)| format!("line{} {line}: {text}", if line.contains(',') { "s" } else { "" })).collect();
        says.extend((more > 0).then(|| format!("and {more} more")));
        if out.room > 0.0 {
            says.insert(0, "wider than the page: the left and right arrow keys move it".into());
        }
        let mut y = h * scale + 6.0 * u;
        if !says.is_empty() {
            y = self.small(&says.join("; "), DIM, x, right, y, out);
        }
        self.stands(l, y, out);
        Ok(())
    }

    /// Move the wide diagram at a place in the file sideways. Says whether there is one.
    pub fn slide(&mut self, at: usize, by: f64) -> bool {
        let Some((from, room)) = self.placed.iter().rfind(|p| p.from <= at).map(|p| (p.from, p.laid.room)).filter(|p| p.1 > 0.0) else { return false };
        let to = self.slid.entry(from).or_insert(0.0);
        *to = (*to + by * self.width).clamp(0.0, room);
        true
    }

    /// Whether what is at a place shows as a picture.
    pub fn drawn(&self, at: usize) -> bool {
        self.placed.iter().rfind(|p| p.from <= at).is_some_and(|p| p.laid.drawn)
    }
}

/// How a shape looks: what fills it, its line, how wide that is, and whether it is dashed.
#[derive(Clone, Copy)]
pub(super) struct Pen {
    pub fill: Option<[f64; 4]>,
    pub line: [f64; 4],
    pub wide: f64,
    pub dashed: bool,
}

impl Diagram {
    /// Draw it on the strip, so far down.
    pub(super) fn draw(&self, brush: &mut dyn Brush, down: f64) {
        let mut look = Look::default();
        for shape in &self.shapes {
            let (role, stroke) = match shape {
                Shape::Text { .. } => continue,
                Shape::Look(l) => {
                    look = *l;
                    continue;
                }
                Shape::Rect { role, stroke, .. } | Shape::Path { role, stroke, .. } => (*role, *stroke),
                Shape::Polygon { role, .. } => (*role, Stroke::Solid),
            };
            let (fill, line, _) = colours(role, look);
            let fill = fill.filter(|_| !matches!(shape, Shape::Path { .. })).map(glass);
            let wide = if stroke == Stroke::Thick { 2.5 } else if look.wide { 2.0 } else if role == Role::Edge { 1.25 } else { 1.0 };
            brush.shape(shape, (self.x + self.scale, self.y + down + self.scale), self.scale, Pen { fill, line: glass(line), wide, dashed: stroke == Stroke::Dashed });
        }
    }
}

/// By Core Graphics, which already counts as the engine does.
pub(super) fn draw_shape(ctx: &CGContext, shape: &Shape, pen: Pen) {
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
