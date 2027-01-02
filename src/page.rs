// The page: the text of the file itself, with its marks hidden where the cursor is not. Every
// letter on the page is a letter of the file and carries its place in it, so there is nothing to
// translate back.
use crate::code::Lines;
use crate::lists::fence;
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use crate::tables::{Cell, cells};
use pulldown_cmark::{LinkType, Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ptr;
use std::rc::Rc;
use std::sync::OnceLock;

#[path = "front.rs"]
mod front;
#[path = "picture.rs"]
mod picture;

pub type Rgb = (u8, u8, u8);
/// The three colours that lead, which ph names by its theme.
pub static LEAD: OnceLock<[Rgb; 3]> = OnceLock::new();
pub fn lead() -> [Rgb; 3] {
    *LEAD.get_or_init(|| [(176, 112, 255), (0, 176, 255), (255, 94, 135)])
}
/// Nearly black. The page paints no ground of its own, so that the one of the terminal and its wallpaper are seen: this is
/// what the tones below are made for, and what a picture for a test stands on.
const BG: Rgb = (11, 9, 18);
const INK: Rgb = (220, 217, 230);
const DIM: Rgb = (143, 138, 163);
const LINE: Rgb = (42, 35, 64);
/// What is selected. ph knows it by this colour and draws its own look for it.
const PICKED: Rgb = (50, 34, 77);
const FOUND: Rgb = (10, 72, 110);
const SIZE: f64 = 15.0;

/// A colour as dark as it has to be for letters of another to be read on it: a contrast of 5.6.
pub fn under(k: Rgb, ink: Rgb) -> Rgb {
    let light = |c: Rgb| [(c.0, 0.2126), (c.1, 0.7152), (c.2, 0.0722)].iter().map(|(v, w)| w * (*v as f64 / 255.0).powf(2.2)).sum::<f64>() + 0.05;
    let dark = |n: u32| mix((0, 0, 0), k, n as f64 / 100.0);
    dark((1..=100).rev().find(|n| light(ink) / light(dark(*n)) >= 5.6).unwrap_or(1))
}

/// Two colours as one, with so much of the second.
pub fn mix(a: Rgb, b: Rgb, much: f64) -> Rgb {
    let part = |a: u8, b: u8| (a as f64 * (1.0 - much) + b as f64 * much).round() as u8;
    (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2))
}

/// A dark tone as light over the ground: as little of it as gives that tone on ours. What shines is itself.
pub fn glass(k: Rgb) -> [f64; 4] {
    let (k, bg) = ([k.0, k.1, k.2].map(|v| v as f64 / 255.0), [BG.0, BG.1, BG.2].map(|v| v as f64 / 255.0));
    if k.iter().any(|v| *v > 0.3) {
        return [k[0], k[1], k[2], 1.0];
    }
    let a = (0..3).map(|i| (k[i] - bg[i]) / (1.0 - bg[i])).fold(0.0, f64::max).max(0.01);
    let of = |i: usize| ((k[i] - bg[i] * (1.0 - a)) / a).clamp(0.0, 1.0);
    [of(0), of(1), of(2), a]
}

/// On our own ground, for a picture that stands by itself.
pub fn grounded(mut px: Vec<u8>) -> Vec<u8> {
    for p in px.chunks_exact_mut(4) {
        let rest = 255 - p[3] as u16;
        for (v, b) in p.iter_mut().zip([BG.0, BG.1, BG.2, 255]) {
            *v = (*v as u16 + (b as u16 * rest + 127) / 255).min(255) as u8;
        }
    }
    px
}

/// As a terminal wants it: each colour whole, and not yet multiplied by how much of it there is.
pub fn straight(mut px: Vec<u8>) -> Vec<u8> {
    for p in px.chunks_exact_mut(4).filter(|p| !matches!(p[3], 0 | 255)) {
        let a = p[3] as u16;
        p[..3].iter_mut().for_each(|v| *v = ((*v as u16 * 255 + a / 2) / a).min(255) as u8);
    }
    px
}
/// The room at the left, where the marks of a title or a list appear.
const LEFT: f64 = 52.0;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Style {
    bold: bool,
    italic: bool,
    code: bool,
    strike: bool,
    dim: bool,
    link: bool,
    /// A mark of Markdown, shown because the cursor is on what it belongs to.
    mark: bool,
    ink: Option<Rgb>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Text,
    Heading(u8),
    Code { fenced: bool, closed: bool },
    Rule,
    /// Front matter that nobody edits now, as a small table.
    Front,
    /// A comment of HTML that nobody edits now: it takes no room.
    Hidden,
    /// Its text shows while the cursor is in it.
    Table,
    /// Shown as it is written, as HTML is.
    Raw,
    /// A line of a file that is code or a diff, and whether a comment over lines goes on in it.
    Line { inside: bool },
    Blank,
}

/// Whole lines of the file that are laid out together.
struct Leaf {
    kind: Kind,
    /// From the start of its first line to the end of its last, without the line break.
    from: usize,
    to: usize,
    /// Where its words begin, behind a "## " or a "- ".
    first: usize,
    x: f64,
    bars: Vec<f64>,
    bullet: Option<String>,
    language: String,
    /// The columns of a table.
    align: Vec<Alignment>,
    /// The files of the pictures in a paragraph that has nothing else.
    pictures: Vec<String>,
}

/// What the parser says of each byte.
#[derive(Clone, Copy, Default)]
struct Byte {
    style: Style,
    /// The thing whose mark it is, as 1 and up.
    of: u32,
    /// A line break that is one on the page too.
    hard: bool,
}

type Letter = (char, usize, Style);

/// A piece of a line that has been measured. Places in the file count from the start of the leaf.
struct Piece {
    ct: CFRetained<CTLine>,
    x: f64,
    base: f64,
    offs: Vec<usize>,
    /// Where each letter starts, and where the last one ends.
    xs: Vec<f64>,
    rainbow: bool,
}

struct Row {
    y: f64,
    h: f64,
    x: f64,
    /// The part of the file it shows, the end excluded.
    from: usize,
    to: usize,
    pieces: Vec<Piece>,
    /// How many of its pieces are marks in the margin.
    margin: usize,
}

enum Deco {
    Fill(Rect, Rgb, f64),
    Frame(Rect, Rgb, f64),
    Image(CFRetained<CGImage>, Rect),
    Diagram(picture::Diagram),
}

struct Laid {
    rows: Vec<Row>,
    ground: Vec<Deco>,
    bullet: Option<Piece>,
    /// Its first line is a task.
    task: bool,
    /// An item or a title with no words yet. The cursor is on the last of its marks, and that is where the words will be.
    bare: bool,
    /// The words of the comments that hang in it, and the box of each with its number.
    said: Vec<(usize, Piece)>,
    boxes: Vec<(usize, Rect)>,
    /// Words that are not in the file.
    words: Vec<Piece>,
    /// It is a picture or a diagram, and how far that can be moved to the left.
    /// What it says that is not in the file, with where: x and y.
    told: Vec<(f64, f64, String)>,
    drawn: bool,
    room: f64,
    height: f64,
}

struct Placed {
    laid: Rc<Laid>,
    kind: Kind,
    key: u64,
    y: f64,
    from: usize,
    /// How many rows are above it.
    above: usize,
    bars: Vec<f64>,
    /// How far down its bars go, over the room before the next leaf.
    bars_to: f64,
}

/// What the layout depends on beside the text.
#[derive(Clone, Copy, PartialEq)]
pub struct Eye {
    pub cursor: usize,
    /// The cursor stands between letters, so the end of a thing still belongs to it.
    pub insert: bool,
    /// One reads, and no source stays open.
    pub reads: bool,
    /// The front matter stays a table also with the cursor in it.
    pub shut: bool,
}

pub struct Page {
    width: f64,
    /// The room at the left. In a narrow pane it is less.
    left: f64,
    u: f64,
    placed: Vec<Placed>,
    pub height: f64,
    /// How far down it has to be laid out, in pixels, and how far below the cursor. To measure letters takes long, and most of
    /// a long page is far from the view. What is below follows when there is time, up to the moment that is said here.
    pub need: (f64, f64),
    pub time: Option<std::time::Instant>,
    /// All of it is laid out.
    pub whole: bool,
    pub links: Vec<Link>,
    /// The language of a file that is no Markdown.
    pub code: Option<String>,
    /// For the text with this number: which of its lines begin inside of a comment, and the number each has.
    starts: (u64, Vec<(bool, String)>),
    /// The folder that pictures are named from.
    pub dir: std::path::PathBuf,
    /// Pictures that are not in it or below, and that somebody wants to see.
    pub allowed: Vec<String>,
    /// It is printed, and nothing can be moved in it.
    pub printed: bool,
    /// The picture or diagram whose source shows over it: since one typed in it, until one leaves it.
    open: Option<usize>,
    images: HashMap<(std::path::PathBuf, std::time::SystemTime), CFRetained<CGImage>>,
    /// The wide tables and diagrams that were moved, and how far.
    slid: HashMap<usize, f64>,
    /// The text as it was read last, whether its front matter was a table, and which hidden part was open.
    read: Option<(String, bool, Option<usize>, Read)>,
    cache: HashMap<u64, Rc<Laid>>,
    /// How many leaves were laid out anew the last time.
    pub anew: usize,
    /// How often the page was laid out.
    pub times: usize,
    fonts: HashMap<(u32, bool, bool, bool), CFRetained<CTFont>>,
    space: CFRetained<CGColorSpace>,
}

/// The parsed file, for one layout.
struct Read {
    bytes: Vec<Byte>,
    things: Vec<(usize, usize)>,
    leaves: Vec<Leaf>,
    links: Vec<Link>,
    /// The comments of HTML that can be hidden, and which of them was open.
    hidden: Vec<(usize, usize)>,
    /// A number for each leaf, of all in it that its look depends on.
    sums: Vec<u64>,
}

/// A link or a picture: the part of the file that it is, and where it leads.
#[derive(Clone)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    pub leads: String,
}

/// Whether it is a block that a diagram is drawn from.
fn mermaid(l: &Leaf) -> bool {
    matches!(l.kind, Kind::Code { .. }) && l.language.split_whitespace().next() == Some("mermaid")
}

fn line_start(s: &str, at: usize) -> usize {
    s[..at].rfind('\n').map_or(0, |i| i + 1)
}

fn line_end(s: &str, at: usize) -> usize {
    s[at..].find('\n').map_or(s.len(), |i| at + i)
}

/// The end of a range without the line breaks behind it.
fn trimmed(s: &str, from: usize, to: usize) -> usize {
    from + s[from..to].trim_end_matches(['\n', '\r']).len()
}

/// Where the front matter ends, before the line break: what stands between two lines of --- at the very top, as Joplin and
/// kb write it. Each line has to look like it, so that nothing of a page that begins with a rule is taken for it.
pub fn front(s: &str) -> Option<usize> {
    let key = |l: &str| l.split_once(':').is_some_and(|(k, v)| !k.is_empty() && k.chars().all(|c| c.is_alphanumeric() || "_-.".contains(c)) && (v.is_empty() || v.starts_with(' ')));
    let mut at = 0;
    for (n, l) in s.split('\n').enumerate() {
        let fine = match (n, l.trim_end()) {
            (0, l) => l == "---",
            (1, l) => key(l),
            (_, "---" | "...") => return Some(at + l.len()),
            (_, t) => t.is_empty() || l.starts_with([' ', '\t', '#']) || t == "-" || l.starts_with("- ") || key(t),
        };
        if !fine {
            return None;
        }
        at += l.len() + 1;
    }
    None
}

/// Whether a text is comments of HTML and nothing else.
fn comments(s: &str) -> bool {
    let mut rest = s.trim();
    while let Some(n) = rest.strip_prefix("<!--").and_then(|r| r.find("-->")) {
        rest = rest[n + 7..].trim_start();
        if rest.is_empty() {
            return true;
        }
    }
    false
}

/// What the parser reads in place of the file is as long, letter for letter. The front matter is not for it: that is one
/// leaf, a small table, or its lines as they are written. So is a comment of HTML, if the cursor that edits is not in it.
fn read(s: &str, parsed: &str, shut: bool, edited: Option<usize>, u: f64, left: f64) -> Read {
    let mut r = Read { bytes: vec![Byte::default(); s.len() + 1], things: vec![], leaves: vec![], links: vec![], hidden: vec![], sums: vec![] };
    let masked = front(s).map(|end| parsed[..end].bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }).collect::<String>() + &parsed[end..]);
    let parsed = masked.as_deref().unwrap_or(parsed);
    let mut st = Style::default();
    let mut lists: Vec<Option<u64>> = vec![];
    let mut quotes: Vec<f64> = vec![];
    let mut bullet: Option<String> = None;
    // The things we are inside of: a number, how far they are read, where they end.
    let mut inside: Vec<(u32, usize, usize)> = vec![];
    // The leaf whose words come now: how far it is read, and itself.
    let mut open: Option<(usize, Leaf)> = None;
    // Inside of a block that is shown as it is written.
    let mut skip = 0;

    fn mark(r: &mut Read, s: &str, from: usize, to: usize, of: u32) {
        if from >= to {
            return;
        }
        // A mark of the paragraph itself, as a backslash, belongs to the letter behind it.
        let of = if of > 0 {
            of
        } else {
            let next = s[to..].chars().next().map_or(0, char::len_utf8);
            r.things.push((from, to + next));
            r.things.len() as u32
        };
        r.bytes[from..to].iter_mut().for_each(|b| *b = Byte { of, style: Style { mark: true, ..b.style }, ..*b });
    }
    let close = |r: &mut Read, open: &mut Option<(usize, Leaf)>| {
        if let Some((_, mut l)) = open.take() {
            l.to = line_end(s, l.to);
            r.leaves.push(l);
        }
    };
    macro_rules! leaf {
        ($kind:expr, $from:expr, $first:expr, $to:expr) => {
            Leaf {
                kind: $kind,
                from: line_start(s, $from),
                to: $to,
                first: $first,
                x: left + 26.0 * u * lists.len() as f64 + 18.0 * u * quotes.len() as f64,
                bars: quotes.clone(),
                bullet: bullet.take(),
                language: String::new(),
                align: vec![],
                pictures: vec![],
            }
        };
    }
    // What lies between the last thing that was read and this one is a mark of what holds both.
    macro_rules! gap {
        ($at:expr) => {
            if let Some(t) = inside.last_mut() {
                let (of, from) = (t.0, t.1);
                t.1 = $at.end.max(from);
                mark(&mut r, s, from, $at.start, of);
            } else if let Some((pos, l)) = &mut open {
                let from = *pos;
                *pos = $at.end.max(from);
                l.to = l.to.max(trimmed(s, l.from, $at.end));
                mark(&mut r, s, from, $at.start, 0);
            } else {
                let l = leaf!(Kind::Text, $at.start, $at.start, trimmed(s, $at.start, $at.end));
                open = Some(($at.end, l));
            }
        };
    }
    for (e, at) in Parser::new_ext(parsed, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS).into_offset_iter() {
        if skip > 0 {
            match e {
                Event::Start(_) => skip += 1,
                Event::End(_) => skip -= 1,
                _ => {}
            }
            continue;
        }
        match e {
            Event::Start(t) => match t {
                Tag::Paragraph => open = Some((at.start, leaf!(Kind::Text, at.start, at.start, trimmed(s, at.start, at.end)))),
                Tag::Heading { level, .. } => {
                    let to = trimmed(s, at.start, at.end);
                    let hashes = s[at.start..to].starts_with('#');
                    // One "-" under a paragraph is far more often a list that is being typed than a title.
                    let kind = if !hashes && s[line_start(s, to)..to].trim() == "-" { Kind::Text } else { Kind::Heading(level_of(level)) };
                    let first = if hashes { at.start + s[at.start..to].bytes().take_while(|b| *b == b'#').count() } else { at.start };
                    let first = first + s[first..to].bytes().take_while(|b| *b == b' ').count();
                    st.bold = kind != Kind::Text;
                    open = Some((first, leaf!(kind, at.start, first, to)));
                }
                Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. } => {
                    gap!(at);
                    if let Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } = &t {
                        let mail = if matches!(t, Tag::Link { link_type: LinkType::Email, .. }) { "mailto:" } else { "" };
                        r.links.push(Link { from: at.start, to: at.end, leads: format!("{mail}{dest_url}") });
                    }
                    match t {
                        Tag::Strong => st.bold = true,
                        Tag::Emphasis => st.italic = true,
                        Tag::Strikethrough => st.strike = true,
                        _ => st.link = true,
                    }
                    r.things.push((at.start, at.end));
                    inside.push((r.things.len() as u32, at.start, at.end));
                }
                Tag::List(first) => {
                    close(&mut r, &mut open);
                    lists.push(first);
                }
                Tag::Item => {
                    bullet = Some(match lists.last_mut() {
                        Some(Some(n)) => {
                            *n += 1;
                            format!("{}.", *n - 1)
                        }
                        _ => ["•", "◦", "▪"][(lists.len().max(1) - 1).min(2)].into(),
                    });
                }
                Tag::BlockQuote(_) => {
                    close(&mut r, &mut open);
                    quotes.push(left + 26.0 * u * lists.len() as f64 + 18.0 * u * quotes.len() as f64 + 2.0 * u);
                    st.dim = true;
                }
                Tag::CodeBlock(kind) => {
                    close(&mut r, &mut open);
                    let to = trimmed(s, at.start, at.end);
                    let last = s[line_start(s, to).max(at.start)..to].trim_start_matches([' ', '>']);
                    let fenced = matches!(kind, CodeBlockKind::Fenced(_));
                    let closed = fenced && s[at.start..to].contains('\n') && (last.starts_with("~~~") || last.starts_with("```"));
                    let mut l = leaf!(Kind::Code { fenced, closed }, at.start, at.start, to);
                    if let CodeBlockKind::Fenced(name) = kind {
                        l.language = name.to_string();
                    }
                    r.leaves.push(l);
                    skip = 1;
                }
                Tag::Table(align) => {
                    close(&mut r, &mut open);
                    let from = line_start(s, at.start);
                    open = Some((at.start, Leaf { align, ..leaf!(Kind::Table, at.start, from, trimmed(s, at.start, at.end)) }));
                }
                Tag::HtmlBlock | Tag::FootnoteDefinition(_) | Tag::MetadataBlock(_) => {
                    close(&mut r, &mut open);
                    let mut l = leaf!(Kind::Raw, at.start, line_start(s, at.start), trimmed(s, at.start, at.end));
                    if comments(&s[at.start..l.to]) {
                        // Between two empty lines the one behind it goes along, or there would be both.
                        let alone = l.from == 0 || s[..l.from].ends_with("\n\n");
                        let to = if alone && s[l.to..].starts_with("\n\n") { l.to + 1 } else { l.to };
                        r.hidden.push((l.from, to));
                        if !edited.is_some_and(|c| (l.from..=to).contains(&c)) {
                            (l.kind, l.to) = (Kind::Hidden, to);
                        }
                    }
                    r.leaves.push(l);
                    skip = 1;
                }
                _ => {}
            },
            Event::End(t) => match t {
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Table => {
                    if let Some((pos, l)) = &open {
                        let (pos, to) = (*pos, l.to);
                        mark(&mut r, s, pos, to, 0);
                    }
                    if matches!(t, TagEnd::Heading(_)) {
                        st.bold = false;
                    }
                    close(&mut r, &mut open);
                }
                TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image => {
                    if let Some((of, from, to)) = inside.pop() {
                        mark(&mut r, s, from, to, of);
                    }
                    match t {
                        TagEnd::Strong => st.bold = matches!(open, Some((_, Leaf { kind: Kind::Heading(_), .. }))),
                        TagEnd::Emphasis => st.italic = false,
                        TagEnd::Strikethrough => st.strike = false,
                        _ => st.link = false,
                    }
                }
                TagEnd::Item => {
                    close(&mut r, &mut open);
                    // An item with no words yet.
                    if bullet.is_some() {
                        let end = line_end(s, at.start);
                        let l = leaf!(Kind::Text, at.start, end, end);
                        r.leaves.push(l);
                    }
                }
                TagEnd::List(_) => {
                    lists.pop();
                }
                TagEnd::BlockQuote(_) => {
                    close(&mut r, &mut open);
                    quotes.pop();
                    st.dim = !quotes.is_empty();
                }
                _ => {}
            },
            Event::Code(_) => {
                gap!(at);
                r.things.push((at.start, at.end));
                let of = r.things.len() as u32;
                let mut n = s[at.clone()].bytes().take_while(|b| *b == b'`').count();
                r.bytes[at.clone()].iter_mut().for_each(|b| b.style = Style { code: true, ..st });
                let within = &s[at.start + n..at.end - n];
                n += (within.starts_with(' ') && within.ends_with(' ') && !within.trim().is_empty()) as usize;
                mark(&mut r, s, at.start, at.start + n, of);
                mark(&mut r, s, at.end - n, at.end, of);
            }
            Event::InlineHtml(_) if s[at.clone()].starts_with("<!--") => {
                gap!(at);
                // With one of the two blanks around it, or around several.
                let before = (0..at.start).rev().find(|i| r.bytes[*i].of == 0).map(|i| s.as_bytes()[i]);
                let to = at.end + (before == Some(b' ') && s[at.end..].starts_with(' ')) as usize;
                r.things.push((at.start, to));
                let of = r.things.len() as u32;
                mark(&mut r, s, at.start, to, of);
            }
            Event::Text(_) | Event::InlineHtml(_) => {
                gap!(at);
                let dim = matches!(e, Event::InlineHtml(_));
                r.bytes[at].iter_mut().for_each(|b| b.style = Style { dim: st.dim || dim, ..st });
            }
            Event::SoftBreak => gap!(at),
            Event::HardBreak => {
                gap!(at);
                if let Some(n) = s[at.clone()].find('\n') {
                    r.bytes[at.start + n].hard = true;
                    mark(&mut r, s, at.start, at.start + n, 0);
                }
            }
            Event::TaskListMarker(done) => {
                let first = at.end + s[at.end..].bytes().take_while(|b| *b == b' ').count();
                let sign = if done { "☑" } else { "☐" };
                match &mut open {
                    Some((pos, l)) => {
                        (*pos, l.first) = (first, first);
                        l.bullet = Some(sign.into());
                    }
                    None => {
                        bullet = Some(sign.into());
                        let l = leaf!(Kind::Text, at.start, first, first);
                        open = Some((first, l));
                    }
                }
            }
            Event::Rule => {
                let l = leaf!(Kind::Rule, at.start, at.start, trimmed(s, at.start, at.end));
                r.leaves.push(l);
            }
            _ => {}
        }
    }
    close(&mut r, &mut open);
    if let Some(end) = front(s) {
        let mut from = 0;
        while from <= end {
            let to = if shut { end } else { line_end(s, from) };
            let kind = if shut { Kind::Front } else { Kind::Raw };
            r.leaves.push(Leaf { kind, from, to, first: from, x: left, bars: vec![], bullet: None, language: String::new(), align: vec![], pictures: vec![] });
            from = to + 1;
        }
    }
    r.leaves.sort_by_key(|l| l.from);
    for l in r.leaves.iter_mut().filter(|l| l.kind == Kind::Text) {
        let all: Vec<&Link> = r.links.iter().filter(|p| (l.first..l.to).contains(&p.from) && s[p.from..].starts_with("![")).collect();
        let ends = all.iter().map(|p| p.to).chain([l.first]);
        let mut between = std::iter::once(l.first).chain(all.iter().map(|p| p.to)).zip(all.iter().map(|p| p.from).chain([l.to]));
        if ends.count() > 1 && between.all(|(a, b)| s.get(a..b).is_some_and(|t| t.trim().is_empty())) {
            l.pictures = all.iter().map(|p| p.leads.clone()).collect();
        }
    }
    // Every line of the file has a place on the page: those that no leaf has are empty, or something
    // that Markdown keeps to itself, as the address of a link.
    let mut all: Vec<Leaf> = vec![];
    let mut given = r.leaves.drain(..).peekable();
    let mut at = 0;
    while at <= s.len() {
        while given.peek().is_some_and(|l| l.from < at) {
            given.next();
        }
        let next = match given.next_if(|l| l.from == at) {
            Some(l) => l,
            None => {
                let to = line_end(s, at);
                let empty = s[at..to].chars().all(|c| " \t>-*+.)0123456789".contains(c));
                Leaf { kind: if empty { Kind::Blank } else { Kind::Raw }, from: at, to, first: if empty { to } else { at }, x: left, bars: vec![], bullet: None, language: String::new(), align: vec![], pictures: vec![] }
            }
        };
        at = next.to + 1;
        all.push(next);
    }
    drop(given);
    r.leaves = all;
    r
}

/// A file that is no Markdown: each line by itself, with its number.
fn lines(s: &str, starts: &[(bool, String)], u: f64, left: f64) -> Read {
    let mut r = Read { bytes: vec![Byte::default(); s.len() + 1], things: vec![], leaves: vec![], links: vec![], hidden: vec![], sums: vec![] };
    let mut from = 0;
    for (l, (inside, number)) in s.split('\n').zip(starts) {
        let to = from + l.len();
        r.leaves.push(Leaf { kind: Kind::Line { inside: *inside }, from, to, first: from, x: left.max(44.0 * u) + 8.0 * u, bars: vec![], bullet: Some(number.clone()), language: String::new(), align: vec![], pictures: vec![] });
        from = to + 1;
    }
    r
}

fn level_of(l: HeadingLevel) -> u8 {
    l as u8
}

/// The letters one sees when the cursor is elsewhere, each with its place in the file.
pub fn plain(s: &str) -> Vec<(char, usize)> {
    let r = read(s, s, true, None, 1.0, LEFT);
    let mut out: Vec<(char, usize)> = vec![];
    for l in &r.leaves {
        let (mut from, mut to) = (l.first, l.to);
        match l.kind {
            Kind::Blank | Kind::Rule | Kind::Hidden | Kind::Front => continue,
            Kind::Code { fenced: true, closed } => {
                from = (line_end(s, l.from) + 1).min(l.to);
                to = if closed { line_start(s, l.to).max(from + 1) - 1 } else { to };
            }
            _ => {}
        }
        if from >= to {
            continue;
        }
        if !out.is_empty() {
            out.push(('\n', l.from - 1));
        }
        let words = matches!(l.kind, Kind::Text | Kind::Heading(_) | Kind::Table);
        // Between two cells is a blank.
        let bar = |c: &(char, usize)| l.kind == Kind::Table && c.0 == '|' && r.bytes[c.1].of > 0;
        out.extend(s[from..to].char_indices().map(|(i, c)| (c, from + i)).filter(|c| !words || r.bytes[c.1].of == 0 || bar(c)).map(|(c, i)| (if bar(&(c, i)) || words && c == '\n' && !r.bytes[i].hard { ' ' } else { c }, i)));
    }
    out
}

/// The same, for a file that may be code.
pub fn letters(s: &str, code: bool) -> Vec<(char, usize)> {
    if code { s.char_indices().map(|(i, c)| (c, i)).collect() } else { plain(s) }
}

/// The title that a link to #name means, by the name that GitHub gives it.
pub fn title(s: &str, name: &str) -> Option<usize> {
    let titles = read(s, s, true, None, 1.0, LEFT).leaves.into_iter().filter(|l| matches!(l.kind, Kind::Heading(_)));
    let letters = plain(s);
    let mut seen: HashMap<String, usize> = HashMap::new();
    titles.map(|l| {
        let words: String = letters.iter().filter(|c| (l.first..l.to).contains(&c.1)).map(|c| c.0).collect();
        let slug: String = words.trim().to_lowercase().chars().filter_map(|c| if c == ' ' { Some('-') } else { (c.is_alphanumeric() || "-_".contains(c)).then_some(c) }).collect();
        let n = seen.entry(slug.clone()).or_default();
        *n += 1;
        (if *n > 1 { format!("{slug}-{}", *n - 1) } else { slug }, l.first)
    }).find(|t| t.0 == name).map(|t| t.1)
}

/// A comment, as a box under the row that has the last of its words.
#[derive(Hash)]
pub struct Said {
    pub at: usize,
    pub text: String,
    /// The small line under its words: where it is, or what the keys do.
    pub under: String,
    /// One is on its row.
    pub on: bool,
    /// It is being typed, and here.
    pub caret: Option<usize>,
    /// It is only shown, and nobody changes it.
    pub sent: bool,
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

/// What lies on the page and does not belong to its text.
#[derive(Default)]
pub struct Over {
    /// The line one is at in a page that is locked.
    pub band: Option<Rect>,
    pub picked: Vec<Rect>,
    pub found: Vec<Rect>,
    /// What has a comment, and whether it is the one the cursor is on.
    pub notes: Vec<(Rect, bool)>,
    /// The cursor, as a block or as a line between two letters.
    pub cursor: Option<(Rect, bool)>,
    /// Around the link that Enter opens.
    pub frames: Vec<Rect>,
    /// From where to where a row goes that has gone out at the top but for what is below its letters.
    pub past: Vec<(f64, f64)>,
}

impl Page {
    pub fn new(width: usize, u: f64) -> Page {
        Page { width: width as f64, left: if width as f64 > 480.0 * u { LEFT } else { 32.0 } * u, u, placed: vec![], height: 0.0, need: (f64::MAX, 0.0), time: None, whole: false, links: vec![], code: None, starts: (0, vec![]), dir: ".".into(), allowed: vec![], printed: false, open: None, images: HashMap::new(), slid: HashMap::new(), read: None, cache: HashMap::new(), anew: 0, times: 0, fonts: HashMap::new(), space: CGColorSpace::new_device_rgb().expect("a space of colours") }
    }

    fn right(&self) -> f64 {
        self.width - if self.left < LEFT * self.u { 16.0 } else { 30.0 } * self.u
    }

    /// Lay out the file as it is now. Only what differs from the last time is measured again.
    pub fn show(&mut self, s: &str, eye: Eye, said: &[Said]) {
        let u = self.u;
        // A block of code that is being opened has no end yet, and all below it would turn into code.
        let line = line_start(s, eye.cursor)..line_end(s, eye.cursor);
        let opening = self.code.is_none() && eye.insert && fence(&s[line.clone()]).is_some() && s.lines().filter(|l| fence(l).is_some()).count() % 2 == 1;
        let masked = opening.then(|| s[..line.start].to_string() + &"x".repeat(line.len()) + &s[line.end..]);
        // The text is read again only if it has changed, or if the cursor goes into something hidden or out of it.
        let shut = eye.shut || front(s).is_some_and(|end| eye.cursor > end);
        let edited = (!eye.reads).then_some(eye.cursor);
        let opened = |r: &Read| edited.and_then(|c| r.hidden.iter().position(|h| (h.0..=h.1).contains(&c)));
        let had = self.read.take().filter(|(text, was, open, r)| !opening && *was == shut && *open == opened(r) && text == s);
        let mut r = match (&self.code, had) {
            (_, Some(had)) => had.3,
            (Some(language), None) => {
                let mut h = DefaultHasher::new();
                s.hash(&mut h);
                if self.starts.0 != h.finish() {
                    let mut colours = Lines::new(language, INK);
                    // In a diff the numbers are those of the file that has changed.
                    let diff = if colours.diff { crate::comments::places(s) } else { vec![] };
                    let start = |(n, l): (usize, &str)| {
                        let was = colours.inside;
                        colours.next(l);
                        (was, diff.get(n).map_or((n + 1).to_string(), |p| if p.2 { p.1.to_string() } else { String::new() }))
                    };
                    self.starts = (h.finish(), s.split('\n').enumerate().map(start).collect());
                }
                lines(s, &self.starts.1, u, self.left)
            }
            (None, None) => read(s, masked.as_deref().unwrap_or(s), shut, edited, u, self.left),
        };
        if opening {
            r.bytes[line].iter_mut().for_each(|b| b.style = Style { mark: true, ..Style::default() });
        }
        if r.sums.is_empty() {
            r.sums = r.leaves.iter().map(|l| {
                let mut h = DefaultHasher::new();
                (&s[l.from..l.to], l.first - l.from, l.x.to_bits(), &l.bullet, &l.language, format!("{:?}", l.kind)).hash(&mut h);
                // A paragraph can change by what is written elsewhere, as the address of a link.
                r.bytes[l.from..l.to].iter().for_each(|b| (b.of > 0, b.style.link, b.style.dim, b.style.bold, b.style.italic).hash(&mut h));
                h.finish()
            }).collect();
        }
        let (mut rows, mut cursor) = (0, None);
        self.whole = true;
        let mut kept = HashMap::new();
        self.placed.clear();
        self.anew = 0;
        self.times += 1;
        let mut y = 18.0 * u;
        let mut blanks = 0;
        let open = self.open.take();
        for (i, l) in r.leaves.iter().enumerate() {
            if l.from > eye.cursor {
                let seen = self.need.0.max(*cursor.get_or_insert(y) + self.need.1);
                if y > seen && self.time.is_none_or(|t| std::time::Instant::now() > t) {
                    self.whole = false;
                    break;
                }
            }
            blanks = if l.kind == Kind::Blank { blanks + 1 } else { 0 };
            let inside = eye.cursor >= l.from && eye.cursor <= l.to;
            let source = !l.pictures.is_empty() || mermaid(l);
            let here = inside && (eye.insert || source && !eye.reads && open == Some(l.from));
            if here && source {
                self.open = Some(l.from);
            }
            let on = |of: u32| {
                let (a, b) = r.things[of as usize - 1];
                here && eye.cursor >= a && eye.cursor <= b
            };
            // All that the look of a leaf depends on.
            let mut h = DefaultHasher::new();
            (r.sums[i], here, blanks.min(2)).hash(&mut h);
            if here {
                eye.cursor.saturating_sub(l.from).min(l.first - l.from + 1).hash(&mut h);
                (eye.cursor <= line_end(s, l.from)).hash(&mut h);
                (l.kind == Kind::Table).then_some(eye.cursor - l.from).hash(&mut h);
                // The line of an indented block that has the cursor shows its indentation.
                matches!(l.kind, Kind::Code { .. }).then(|| line_start(s, eye.cursor) - l.from).hash(&mut h);
                r.bytes[l.from..l.to].iter().filter(|b| b.of > 0).for_each(|b| on(b.of).hash(&mut h));
            }
            (here && eye.insert).hash(&mut h);
            if let Some(by) = self.slid.get(&l.from) {
                by.to_bits().hash(&mut h);
            }
            // A picture may be another one by now, and a line that has no letter to show its number.
            l.pictures.iter().for_each(|p| (p, self.file(p).and_then(|f| f.metadata().ok()?.modified().ok())).hash(&mut h));
            let hung: Vec<(usize, &Said)> = said.iter().enumerate().filter(|(_, c)| (l.from..=l.to).contains(&c.at)).collect();
            hung.iter().for_each(|(i, c)| (i, c.at - l.from, &c.text, &c.under, c.on, c.sent, c.caret).hash(&mut h));
            let key = h.finish();
            let laid = match self.cache.get(&key) {
                Some(l) => l.clone(),
                None => {
                    self.anew += 1;
                    let mut laid = self.lay(s, l, &r, here, eye.cursor, eye.insert, blanks, &on);
                    if here && source {
                        self.below(s, l, &mut laid);
                    }
                    // From the last on, so that those on the same row stand in their order.
                    hung.iter().rev().for_each(|(i, c)| self.hang(&mut laid, *i, c, c.at - l.from));
                    Rc::new(laid)
                }
            };
            kept.insert(key, laid.clone());
            let next = r.leaves.get(i + 1);
            let after = match (l.kind, next.map(|n| n.kind)) {
                (Kind::Blank, _) | (_, Some(Kind::Blank | Kind::Hidden) | None) => if l.kind == Kind::Heading(1) { 5.0 } else { 0.0 },
                (Kind::Heading(n), _) => [18.0, 13.0, 8.0, 5.0, 5.0, 5.0][n as usize - 1],
                (Kind::Line { .. }, _) => 0.0,
                // The gap of what one sees before it. At the top and behind an empty line there is none.
                (Kind::Hidden, _) if r.leaves[..i].iter().rfind(|l| l.kind != Kind::Hidden).is_none_or(|l| l.kind == Kind::Blank) => 0.0,
                _ => 4.5,
            } * u;
            let bars_to = y + laid.height + if next.is_some_and(|n| n.bars.len() >= l.bars.len()) { after } else { 0.0 };
            let height = laid.height;
            let above = rows;
            rows += laid.rows.len();
            self.placed.push(Placed { laid, kind: l.kind, key, y, from: l.from, above, bars: l.bars.clone(), bars_to });
            y += height + after;
        }
        self.cache = kept;
        self.links.clone_from(&r.links);
        self.height = y + 24.0 * u;
        if !opening {
            let open = opened(&r);
            self.read = Some((s.into(), shut, open, r));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lay(&mut self, s: &str, l: &Leaf, r: &Read, here: bool, cursor: usize, insert: bool, blanks: usize, on: &dyn Fn(u32) -> bool) -> Laid {
        let u = self.u;
        let right = self.right();
        let mut out = Laid { rows: vec![], ground: vec![], bullet: None, task: matches!(l.bullet.as_deref(), Some("☑" | "☐")), bare: false, said: vec![], boxes: vec![], words: vec![], told: vec![], drawn: false, room: 0.0, height: 0.0 };
        let dim = Style { mark: true, ..Style::default() };
        let letters = |from: usize, to: usize, st: Style| -> Vec<Letter> { s[from..to].char_indices().map(|(i, c)| (if c == '\t' { ' ' } else { c }, from + i - l.from, st)).collect() };
        let in_first = here && cursor <= line_end(s, l.from);
        if !here && !l.pictures.is_empty() && self.lay_pictures(l, right, &mut out) {
            return out;
        }
        if !here && mermaid(l) && self.lay_diagram(s, l, right, &mut out) {
            return out;
        }
        let above = if !here && l.pictures.iter().any(|p| self.elsewhere(p)) { self.small("a picture from another folder, shown when you open it like a link", (255, 190, 120), l.x, right, 0.0, &mut out) } else { 0.0 };
        match l.kind {
            Kind::Blank => {
                // Where one types the line is as high as with a letter in it.
                let h = if blanks == 1 && !(here && insert) { 13.0 } else { 23.0 } * u;
                let mut row = Row { y: 0.0, h, x: l.x, from: 0, to: l.to - l.from, pieces: vec![], margin: 0 };
                if here && l.to > l.from {
                    row.pieces = self.measure(&letters(l.from, l.to, dim), SIZE * 0.8 * u, right - l.x, true, l.x, 0.0, h).into_iter().take(1).collect();
                }
                out.rows.push(row);
                out.height = h;
            }
            // A row without height, by which the cursor goes into it from below.
            Kind::Hidden => out.rows.push(Row { y: 0.0, h: 0.0, x: l.x, from: line_start(s, l.to) - l.from, to: l.to - l.from, pieces: vec![], margin: 0 }),
            Kind::Front => self.lay_front(s, l, right, &mut out),
            Kind::Rule => {
                let mut row = Row { y: 0.0, h: 20.0 * u, x: l.x, from: 0, to: l.to - l.from, pieces: vec![], margin: 0 };
                if here {
                    row.pieces = self.measure(&letters(l.from, l.to, dim), SIZE * u, right - l.x, true, l.x, 0.0, row.h);
                } else {
                    out.ground.push(Deco::Fill(Rect { x: l.x, y: 10.0 * u, w: right - l.x, h: u }, LINE, 0.0));
                }
                out.rows.push(row);
                out.height = 20.0 * u;
            }
            Kind::Line { inside } => {
                let language = self.code.clone().unwrap_or_default();
                let mut colours = Lines::new(&language, lead()[0]);
                colours.inside = inside;
                let (h, mut y, mut at, mut text) = (19.0 * u, 0.0, 0, vec![]);
                for (t, ink) in colours.next(&s[l.from..l.to]) {
                    for c in t.chars() {
                        text.push((if c == '\t' { ' ' } else { c }, at, Style { code: true, ink, ..Style::default() }));
                        at += c.len_utf8();
                    }
                }
                let sign = text.first().filter(|t| colours.diff && t.2.ink.is_some()).map(|t| t.0);
                let pieces = self.measure(&text, SIZE * u, right - l.x, true, l.x, 0.0, h);
                let n = pieces.len();
                if n == 0 {
                    out.rows.push(Row { y, h, x: l.x, from: 0, to: at, pieces: vec![], margin: 0 });
                    y = h;
                }
                for (i, mut p) in pieces.into_iter().enumerate() {
                    p.base += y;
                    let (a, b) = (p.offs[0], if i + 1 == n { at } else { *p.offs.last().expect("a letter") + 1 });
                    out.rows.push(Row { y, h, x: l.x, from: a, to: b, pieces: vec![p], margin: 0 });
                    y += h;
                }
                if let Some(ground) = [('+', (15, 32, 28)), ('-', (44, 18, 30))].iter().find(|g| Some(g.0) == sign && !inside).map(|g| g.1) {
                    out.ground.push(Deco::Fill(Rect { x: l.x - 6.0 * u, y: 0.0, w: right - l.x + 12.0 * u, h: y }, ground, 0.0));
                }
                let number: Vec<Letter> = l.bullet.iter().flat_map(|b| b.chars()).map(|c| (c, 0, Style { mark: true, ..Style::default() })).collect();
                if let Some(mut p) = self.measure(&number, 13.0 * u, 1e6, true, 0.0, 0.0, h).pop() {
                    p.x = l.x - 14.0 * u - p.xs.last().unwrap_or(&0.0);
                    out.bullet = Some(p);
                }
                out.height = y;
            }
            // The line of dashes is only to be seen while one types in it.
            Kind::Table if !here || s[l.from..cursor].matches('\n').count() != 1 => {
                self.lay_table(s, l, r, right, here.then_some(cursor), on, &mut out);
                self.boxes(&mut out, s, l, r);
            }
            Kind::Code { .. } | Kind::Raw | Kind::Table => self.lay_code(s, l, here, cursor, right, &mut out),
            Kind::Text | Kind::Heading(_) => {
                let (size, before, height) = match l.kind {
                    Kind::Heading(1) => (36.0, 4.0, 36.0 * 1.35),
                    Kind::Heading(2) => (25.0, 28.0, 25.0 * 1.35),
                    Kind::Heading(3) => (19.0, 18.0, 19.0 * 1.35),
                    Kind::Heading(_) => (SIZE, 12.0, SIZE * 1.35),
                    _ => (SIZE, 0.0, 23.0),
                };
                let (height, mut y) = (height * u, before * u + above);
                // The lines of the file, one after the other while the cursor is in them, or as one text.
                let mut lines: Vec<(usize, Vec<Letter>, usize)> = vec![(l.first, vec![], l.first)];
                for (i, c) in s[l.first..l.to].char_indices() {
                    let at = l.first + i;
                    let b = r.bytes[at];
                    let cur = lines.last_mut().expect("one line at least");
                    if c == '\n' && (here || b.hard) && (b.of == 0 || on(b.of)) {
                        cur.2 = at;
                        lines.push((at + 1, vec![], at + 1));
                    } else if b.of == 0 || on(b.of) {
                        cur.1.push((if c == '\n' || c == '\t' { ' ' } else { c }, at - l.from, b.style));
                        cur.2 = at + c.len_utf8();
                    } else {
                        cur.2 = at + c.len_utf8();
                    }
                }
                let quiet = matches!(l.kind, Kind::Heading(5..));
                for (from, mut text, to) in lines {
                    if quiet {
                        text.iter_mut().for_each(|t| t.2.dim = true);
                    }
                    let pieces = self.measure(&text, size * u, right - l.x, false, l.x, y, height);
                    let n = pieces.len();
                    if n == 0 {
                        out.rows.push(Row { y, h: height, x: l.x, from: from - l.from, to: to - l.from, pieces: vec![], margin: 0 });
                        y += height;
                    }
                    for (i, mut p) in pieces.into_iter().enumerate() {
                        p.base += i as f64 * height;
                        p.rainbow = l.kind == Kind::Heading(1) && text.iter().all(|t| t.2 == text[0].2);
                        let a = if i == 0 { from - l.from } else { p.offs[0] };
                        let b = if i + 1 == n { to - l.from } else { *p.offs.last().expect("a letter") + 1 };
                        out.rows.push(Row { y, h: height, x: l.x, from: a, to: b, pieces: vec![p], margin: 0 });
                        y += height;
                    }
                }
                self.boxes(&mut out, s, l, r);
                if l.kind == Kind::Heading(2) {
                    out.ground.push(Deco::Fill(Rect { x: l.x, y: y + 5.0 * u, w: right - l.x, h: u }, LINE, 0.0));
                    y += 6.0 * u;
                }
                out.height = y;
            }
        }
        // What stands before the words of a title or an item: its marks when the cursor is on that line.
        if l.first > l.from && !matches!(l.kind, Kind::Blank) && let Some(row) = out.rows.first_mut() {
            let (y, h) = (row.y, row.h);
            if in_first {
                // The mark of an item stands where its bullet or number is, and in the same letters.
                let item = l.bullet.is_some();
                let st = if item { Style { dim: true, ..Style::default() } } else { dim };
                let p = self.measure(&letters(l.from, l.first, st), SIZE * u, 1e6, true, 0.0, y, h);
                for mut p in p {
                    let end = s[l.from..l.first].trim_end().chars().count();
                    let x = if item { l.x - 8.0 * u - p.xs[end.min(p.xs.len() - 1)] } else { l.x - *p.xs.last().unwrap_or(&0.0) };
                    let x = x.max(2.0 * u);
                    p.x = x;
                    p.xs.iter_mut().for_each(|v| *v += x);
                    // Behind it is where the words begin, also as long as there are none.
                    *p.xs.last_mut().expect("an end") = l.x;
                    out.rows[0].pieces.insert(0, p);
                    out.rows[0].margin = 1;
                }
                out.rows[0].from = 0;
            } else if row.pieces.is_empty() && !out.drawn {
                row.from = 0;
                out.bare = true;
            }
            if in_first {
            } else if out.task {
                let done = l.bullet.as_deref() == Some("☑");
                let r = Rect { x: l.x - 21.0 * u, y: y + (h - 13.0 * u) / 2.0, w: 13.0 * u, h: 13.0 * u };
                if done {
                    out.ground.push(Deco::Fill(r, lead()[0], 3.5 * u));
                    let text = [('✓', 0, Style { bold: true, ink: Some(BG), ..Style::default() })];
                    if let Some(mut p) = self.measure(&text, 11.0 * u, 1e6, false, 0.0, y, h).pop() {
                        p.x = r.x + (r.w - p.xs.last().unwrap_or(&0.0)) / 2.0;
                        out.bullet = Some(p);
                    }
                } else {
                    out.ground.push(Deco::Frame(r, DIM, 3.5 * u));
                }
            } else if let Some(b) = &l.bullet {
                let text: Vec<Letter> = b.chars().map(|c| (c, 0, Style { dim: true, ..Style::default() })).collect();
                if let Some(mut p) = self.measure(&text, SIZE * u, 1e6, false, 0.0, y, h).pop() {
                    p.x = l.x - 8.0 * u - p.xs.last().unwrap_or(&0.0);
                    out.bullet = Some(p);
                }
            }
        }
        out
    }

    /// Put a comment under a row, and all that is below it further down.
    fn hang(&mut self, out: &mut Laid, number: usize, c: &Said, at: usize) {
        let u = self.u;
        let Some(cut) = out.rows.iter().rfind(|r| r.from <= at).or(out.rows.first()).map(|r| r.y + r.h) else { return };
        let (left, right, high) = (self.left + 13.0 * u, self.right() - 12.0 * u, 21.0 * u);
        let (x, mut y) = (left + 17.0 * u, cut + 12.0 * u);
        let (mut words, mut small, mut caret, mut from) = (vec![], vec![], None, 0);
        for line in c.text.split('\n') {
            let text: Vec<Letter> = line.char_indices().map(|(i, k)| (k, from + i, Style::default())).collect();
            let mut pieces = self.measure(&text, 14.5 * u, right - x - 14.0 * u, false, x, y, high);
            for (i, p) in pieces.iter_mut().enumerate() {
                p.base += i as f64 * high;
            }
            if let Some(k) = c.caret.filter(|k| (from..=from + line.len()).contains(k)) {
                let on = pieces.iter().enumerate().find_map(|(i, p)| Some((i, p.xs[p.offs.iter().position(|o| *o == k)?])));
                let (i, x) = on.or(pieces.last().and_then(|p| Some((pieces.len() - 1, *p.xs.last()?)))).unwrap_or((0, x));
                caret = Some(Rect { x, y: y + i as f64 * high + 2.0 * u, w: 2.0 * u, h: high - 4.0 * u });
            }
            y += pieces.len().max(1) as f64 * high;
            words.extend(pieces);
            from += line.len() + 1;
        }
        for (i, mut p) in self.measure(&picture::words(&c.under, micro_mermaid::Face::Plain, Some((143, 138, 163))), 12.0 * u, right - x - 14.0 * u, false, x, y, 17.0 * u).into_iter().enumerate() {
            p.base += i as f64 * 17.0 * u;
            y += 17.0 * u;
            small.push(p);
        }
        let r = Rect { x: left, y: cut + 5.0 * u, w: right - left, h: y - cut + 2.0 * u };
        let by = r.h + 11.0 * u;
        // A row that nobody sees has no height and stays, or the next one would hang above this one.
        for row in out.rows.iter_mut().filter(|r| r.y >= cut && r.h > 0.0) {
            row.y += by;
            row.pieces.iter_mut().for_each(|p| p.base += by);
        }
        out.words.iter_mut().filter(|p| p.base > cut + 14.0 * u).for_each(|p| p.base += by);
        out.said.iter_mut().filter(|p| p.1.base > cut).for_each(|p| p.1.base += by);
        out.boxes.iter_mut().filter(|b| b.1.y >= cut).for_each(|b| b.1.y += by);
        for d in &mut out.ground {
            if let Deco::Diagram(d) = d {
                d.y += if d.y >= cut { by } else { 0.0 };
            }
            let (Deco::Fill(r, ..) | Deco::Frame(r, ..) | Deco::Image(_, r)) = d else { continue };
            if r.y >= cut {
                r.y += by;
            } else if r.y + r.h > cut + u {
                // The ground of a block of code goes on behind it.
                r.h += by;
            }
        }
        out.ground.push(Deco::Fill(r, if c.sent { (15, 32, 28) } else if c.caret.is_some() { (33, 17, 38) } else { (14, 24, 44) }, 7.0 * u));
        out.ground.push(Deco::Frame(r, if c.on { lead()[0] } else { LINE }, 7.0 * u));
        out.ground.push(Deco::Fill(Rect { x: r.x + 6.0 * u, y: r.y + 7.0 * u, w: 3.0 * u, h: r.h - 14.0 * u }, if c.sent { (110, 200, 140) } else { lead()[if c.caret.is_some() { 2 } else { 1 }] }, 1.5 * u));
        out.ground.extend(caret.map(|r| Deco::Fill(r, lead()[2], 0.0)));
        out.words.extend(small);
        out.said.extend(words.into_iter().map(|p| (number, p)));
        out.boxes.push((number, r));
        out.height += by;
    }

    /// The columns share the width as in ph view: each wants its longest cell and needs its longest word, and what
    /// is left after the needs goes to each by how much more it wants. If the needs are more than there is, the table
    /// is wider than the page and moves sideways.
    #[allow(clippy::too_many_arguments)] // all of what lay() knows
    fn lay_table(&mut self, s: &str, l: &Leaf, r: &Read, right: f64, cursor: Option<usize>, on: &dyn Fn(u32) -> bool, out: &mut Laid) {
        let (u, n) = (self.u, l.align.len().max(1));
        let (high, size) = (21.0 * u, |row: usize| if row == 0 { 12.0 } else { 14.0 } * u);
        let pad = (13.0 * u).min((right - l.x) / n as f64 / 4.0);
        // The rows, with where each begins. The line under the head is none.
        let mut at = l.from;
        let mut rows: Vec<(usize, Vec<Cell>)> = vec![];
        for line in s[l.from..l.to].split('\n') {
            rows.push((at, cells(line)));
            at += line.len() + 1;
        }
        let cell = |row: usize, (at, c): (usize, &Cell)| -> Vec<Letter> {
            let (a, b) = (at + c.a, at + c.b);
            // An empty cell has a place for the cursor, and so has the end of the one that one types in.
            let mut to = if a == b && s[a..].starts_with(' ') { b + 1 } else { b };
            if let Some(x) = cursor.filter(|x| (at + c.from..=at + c.to).contains(x) && *x >= b) {
                to = to.max(x + 1).min(s.len());
            }
            let shown = s[a..to].char_indices().map(|(i, c)| (c, a + i)).filter(|(_, i)| *i >= b || r.bytes[*i].of == 0 || cursor.is_some() && on(r.bytes[*i].of));
            shown.map(|(c, i)| {
                let st = if i < b { r.bytes[i].style } else { Style::default() };
                (if i >= b || c == '\t' { ' ' } else { c }, i - l.from, Style { bold: row == 0 || st.bold, dim: row == 0 || st.dim, ..st })
            }).collect()
        };
        let (mut need, mut want) = (vec![0f64; n], vec![0f64; n]);
        for (i, (at, row)) in rows.iter().enumerate().filter(|r| r.0 != 1) {
            for (c, one) in row.iter().enumerate().take(n) {
                let text = cell(i, (*at, one));
                for p in self.measure(&text, size(i), 1e6, false, 0.0, 0.0, high) {
                    want[c] = want[c].max(p.xs[p.offs.len()] + 4.0 * u);
                    let mut from = 0.0;
                    for (k, x) in p.xs.iter().enumerate() {
                        if text.get(k).is_none_or(|t| t.0 == ' ') {
                            need[c] = need[c].max(x - from + 4.0 * u);
                            from = p.xs[(k + 1).min(p.offs.len())];
                        }
                    }
                }
            }
        }
        let mut room = right - l.x - 2.0 * pad * n as f64;
        // A word that is longer than half the page is broken, as an address.
        need.iter_mut().zip(&want).for_each(|(a, w)| *a = a.min(room / 2.0).min(*w));
        if need.iter().sum::<f64>() > room {
            // Then each has room for a few words too.
            need.iter_mut().zip(&want).for_each(|(a, w)| *a = a.max(w.min(130.0 * u)));
            out.room = need.iter().sum::<f64>() - room;
            room += out.room;
        }
        let left = l.x - self.slid.get(&l.from).map_or(0.0, |by| by.min(out.room));
        let right = right + out.room - (l.x - left);
        let (needs, wants): (f64, f64) = (need.iter().sum(), want.iter().sum());
        let widths: Vec<f64> = if wants <= room {
            want.iter().map(|w| w + (room - wants) * if wants > 0.0 { w / wants } else { 1.0 / n as f64 }).collect()
        } else {
            let more: f64 = need.iter().zip(&want).map(|(a, w)| w - a).sum();
            need.iter().zip(&want).map(|(a, w)| a + (room - needs).max(0.0) * (w - a) / more.max(1.0)).collect()
        };
        let mut y = 0.0;
        for (k, (at, row)) in rows.iter().enumerate() {
            let (from, to) = (at - l.from, line_end(s, *at).min(l.to) - l.from);
            // The line of dashes under the head has a place, and no height.
            if k == 1 {
                out.rows.push(Row { y, h: 0.0, x: left + pad, from, to, pieces: vec![], margin: 0 });
                continue;
            }
            let (i, first, mut x) = (k.saturating_sub(1), out.rows.len(), left);
            for (c, one) in row.iter().enumerate().take(n) {
                let pieces = self.measure(&cell(i, (*at, one)), size(i), widths[c] + u, false, x + pad, y + 8.0 * u, high);
                for (j, mut p) in pieces.into_iter().enumerate() {
                    let spare = (widths[c] - (p.xs[p.offs.len()] - p.x)).max(0.0);
                    let shift = match l.align[c] {
                        Alignment::Right => spare,
                        Alignment::Center => spare / 2.0,
                        _ => 0.0,
                    };
                    p.x += shift;
                    p.xs.iter_mut().for_each(|v| *v += shift);
                    p.base += j as f64 * high;
                    if out.rows.len() == first + j {
                        out.rows.push(Row { y: y + 8.0 * u + j as f64 * high, h: high, x: x + pad, from, to, pieces: vec![], margin: 0 });
                    }
                    out.rows[first + j].pieces.push(p);
                }
                x += widths[c] + 2.0 * pad;
            }
            if out.rows.len() == first {
                out.rows.push(Row { y: y + 8.0 * u, h: high, x: left + pad, from, to, pieces: vec![], margin: 0 });
            }
            let end = y + (out.rows.len() - first) as f64 * high + 16.0 * u;
            let ground = Rect { x: left, y, w: right - left, h: end - y };
            if i == 0 {
                out.ground.push(Deco::Fill(ground, (23, 17, 40), 9.0 * u));
            } else {
                if i % 2 == 0 {
                    out.ground.push(Deco::Fill(ground, (15, 12, 25), 0.0));
                }
                out.ground.push(Deco::Fill(Rect { h: u, ..ground }, (28, 23, 48), 0.0));
            }
            y = end;
        }
        out.ground.push(Deco::Frame(Rect { x: left, y: 0.0, w: right - left, h: y }, LINE, 9.0 * u));
        if out.room > 0.0 {
            y = self.small("wider than the page: the left and right arrow keys move it", DIM, l.x, self.right(), y + 4.0 * u, out);
        }
        out.height = y;
    }

    fn lay_code(&mut self, s: &str, l: &Leaf, here: bool, cursor: usize, right: f64, out: &mut Laid) {
        let u = self.u;
        let raw = matches!(l.kind, Kind::Raw | Kind::Table);
        let (fenced, closed) = if let Kind::Code { fenced, closed } = l.kind { (fenced, closed) } else { (false, false) };
        let mut colours = Lines::new(if raw { "" } else { &l.language }, lead()[0]);
        let pad = 13.0 * u;
        let x = if raw { l.x } else { l.x + pad };
        // In a list the block is indented, and that is not part of the code.
        let indent = if raw { 0 } else if fenced { l.first - l.from } else { 4 };
        // Over a diagram that is not drawn stands why.
        let above = out.words.last().map_or(0.0, |p| p.base + 9.0 * u);
        let mut y = above + if raw || fenced { 0.0 } else { pad * 0.8 };
        let count = s[l.from..l.to].split('\n').count();
        let mut at = l.from;
        for (n, line) in s[l.from..l.to].split('\n').enumerate() {
            let fence = fenced && (n == 0 || closed && n + 1 == count);
            let h = if fence { 20.0 } else { 19.0 } * u;
            let cursor_here = here && cursor >= at && cursor <= at + line.len();
            let hidden = if cursor_here { 0 } else { line.bytes().take(indent).take_while(|b| *b == b' ' || *b == b'>').count() };
            let mut text: Vec<Letter> = vec![];
            let mut i = hidden;
            if fence {
                if here {
                    text = line[hidden..].char_indices().map(|(i, c)| (c, at - l.from + hidden + i, Style { mark: true, ..Style::default() })).collect();
                }
            } else {
                for (t, ink) in colours.next(&line[hidden..]) {
                    for c in t.chars() {
                        text.push((if c == '\t' { ' ' } else { c }, at - l.from + i, Style { code: true, dim: raw, ink, ..Style::default() }));
                        i += c.len_utf8();
                    }
                }
            }
            let pieces = self.measure(&text, SIZE * u, right - x - if raw { 0.0 } else { pad }, true, x, y, h);
            let n = pieces.len();
            if n == 0 {
                out.rows.push(Row { y, h, x, from: at - l.from, to: at - l.from + line.len(), pieces: vec![], margin: 0 });
                y += h;
            }
            for (i, mut p) in pieces.into_iter().enumerate() {
                p.base += i as f64 * h;
                let a = if i == 0 { at - l.from } else { p.offs[0] };
                let b = if i + 1 == n { at - l.from + line.len() } else { *p.offs.last().expect("a letter") + 1 };
                out.rows.push(Row { y, h, x, from: a, to: b, pieces: vec![p], margin: 0 });
                y += h;
            }
            at += line.len() + 1;
        }
        if !raw {
            y += if closed { 0.0 } else { pad * 0.8 };
            let r = Rect { x: l.x, y: above, w: right - l.x, h: y - above };
            out.ground.push(Deco::Fill(r, (21, 16, 36), 8.0 * u));
            out.ground.push(Deco::Frame(r, LINE, 8.0 * u));
        }
        out.height = y;
    }

    /// The box behind code in a line, the line under a link and through what is struck out.
    fn boxes(&self, out: &mut Laid, s: &str, l: &Leaf, r: &Read) {
        let u = self.u;
        let mut ground = vec![];
        for row in &out.rows {
            for p in &row.pieces {
                let st = |i: usize| r.bytes[l.from + p.offs[i]].style;
                let mut i = 0;
                while i < p.offs.len() {
                    let one = st(i);
                    let n = (i..p.offs.len()).take_while(|j| st(*j) == one).count();
                    let last = i + n - 1;
                    let blank = last > i && s.as_bytes()[l.from + p.offs[last]] == b' ' && last + 1 == p.offs.len();
                    let r = Rect { x: p.xs[i], y: row.y, w: p.xs[last + !blank as usize] - p.xs[i], h: row.h };
                    if one.code && !one.mark {
                        let w = if last + 1 < p.offs.len() { r.w - 3.0 * u } else { r.w };
                        let r = Rect { x: r.x - 3.0 * u, y: row.y + 1.5 * u, w: w + 6.0 * u, h: row.h - 3.0 * u };
                        ground.push(Deco::Fill(r, (27, 21, 48), 5.0 * u));
                        ground.push(Deco::Frame(r, LINE, 5.0 * u));
                    }
                    if one.link && !one.mark {
                        ground.push(Deco::Fill(Rect { y: p.base + 3.0 * u, h: u.max(1.0) / 2.0, ..r }, lead()[1], 0.0));
                    }
                    if one.strike && !one.mark {
                        ground.push(Deco::Fill(Rect { y: p.base - 5.0 * u, h: u, ..r }, DIM, 0.0));
                    }
                    i += n;
                }
            }
        }
        out.ground.extend(ground);
    }

    fn font(&mut self, size: f64, s: Style) -> CFRetained<CTFont> {
        let mono = s.code || s.mark;
        let (bold, italic) = (s.bold && !s.mark, s.italic && !s.mark);
        let key = ((size * 10.0) as u32, bold, italic, mono);
        if let Some(f) = self.fonts.get(&key) {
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
        self.fonts.insert(key, f.clone());
        f
    }

    /// Break letters into lines of a width, at any letter if so asked, and say where each letter is.
    #[allow(clippy::too_many_arguments)]
    fn measure(&mut self, text: &[Letter], size: f64, width: f64, hard: bool, x: f64, y: f64, height: f64) -> Vec<Piece> {
        if text.is_empty() {
            return vec![];
        }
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
                let ink = match st {
                    Style { mark: true, .. } => DIM,
                    Style { ink: Some(c), .. } => c,
                    Style { link: true, .. } => lead()[1],
                    Style { code: true, dim: false, .. } if !hard => (217, 184, 255),
                    Style { dim: true, .. } => DIM,
                    Style { bold: true, .. } => (255, 255, 255),
                    _ => INK,
                };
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
                // In the middle of a word that is longer than the line: rather after a mark in it.
                let word = |i: usize| text.get(i).is_some_and(|x| x.0.is_ascii_alphanumeric());
                if !hard && word(to - 1) && word(to) && let Some(m) = text[c..to].iter().rposition(|x| "/-_.".contains(x.0)) {
                    to = c + m + 1;
                    len = units[to] - at;
                }
                // Code goes to the next row at a blank, if there is one not too far back.
                if hard && to < text.len() && let Some(m) = text[c..to].iter().rposition(|x| x.0 == ' ').filter(|m| *m * 2 > to - c) {
                    to = c + m + 1;
                    len = units[to] - at;
                }
                let ct = setter.line(CFRange { location: at, length: len });
                let (mut up, mut down, mut lead) = (0.0, 0.0, 0.0);
                ct.typographic_bounds(&mut up, &mut down, &mut lead);
                let xs = carets(&ct, &units[c..to], at + len).into_iter().map(|v| x + v).collect();
                out.push(Piece { ct, x, base: y + (height + up - down) / 2.0, offs: text[c..to].iter().map(|t| t.1).collect(), xs, rainbow: false });
                c = to;
            }
            out
        }
    }

    // ---- where things are ----

    // Nothing here goes over the whole page: a page may be long, and each of these is asked several times for a key.

    /// The leaves that have a part of the file, the end included.
    fn within(&self, from: usize, to: usize) -> &[Placed] {
        let a = self.placed.partition_point(|p| p.from <= from).saturating_sub(1);
        &self.placed[a..self.placed.partition_point(|p| p.from <= to).max(a)]
    }

    /// The leaf that a place is in.
    fn leaf(&self, at: usize) -> Option<&Placed> {
        self.placed.get(self.placed.partition_point(|p| p.from <= at).checked_sub(1)?)
    }

    /// The leaves of which something is to be seen between two heights.
    fn between(&self, top: f64, end: f64) -> &[Placed] {
        let a = self.placed.partition_point(|p| p.y <= top - 4.0).saturating_sub(1);
        &self.placed[a..self.placed.partition_point(|p| p.y - 4.0 < end).max(a)]
    }

    fn row(&self, n: usize) -> Option<(&Placed, &Row)> {
        let p = self.placed.get(self.placed.partition_point(|p| p.above <= n).checked_sub(1)?)?;
        Some((p, p.laid.rows.get(n - p.above)?))
    }

    /// Whether what is laid out is this text, and a place in it is there.
    pub fn has(&self, s: &str, at: usize) -> bool {
        self.read.as_ref().is_none_or(|r| r.0 == s) && (self.whole || self.placed.last().is_some_and(|p| at < p.from))
    }

    /// Whether a place is in front matter or in a comment of HTML that is not drawn.
    pub fn unseen(&self, s: &str, at: usize) -> bool {
        let from = if s[at..].starts_with("<!--") { Some(at) } else { s[..at].rfind("<!--") };
        let within = from.is_some_and(|f| s[f..].find("-->").is_some_and(|n| f + n + 3 > at));
        self.code.is_none() && (within || front(s).is_some_and(|end| at <= end)) && self.near(at, at, at + 1).is_none()
    }

    /// Where a place in the file is on the page: its row, its letter, and whether that letter is shown.
    /// A place at the end of a line is behind its last letter.
    pub fn find(&self, at: usize) -> Option<(usize, Rect, bool)> {
        let u = self.u;
        let mut behind = None;
        let rows = self.leaf(at).into_iter().flat_map(|p| p.laid.rows.iter().enumerate().map(move |(i, r)| (p.above + i, (p, r))));
        for (n, (p, r)) in rows {
            if at < p.from + r.from {
                break;
            }
            let o = at - p.from;
            for q in &r.pieces {
                if let Some(i) = q.offs.iter().position(|v| *v == o) {
                    return Some((n, Rect { x: q.xs[i], y: p.y + r.y, w: (q.xs[i + 1] - q.xs[i]).max(5.0 * u), h: r.h }, true));
                }
            }
            if o <= r.to {
                let x = r.pieces.last().and_then(|q| q.xs.last().copied()).unwrap_or(r.x);
                behind = Some((n, Rect { x, y: p.y + r.y, w: 7.0 * u, h: r.h }, o == r.to));
            }
        }
        behind
    }

    /// The first place from here on in a part of the file that is a letter on the page, or else the last before it.
    pub fn near(&self, at: usize, from: usize, to: usize) -> Option<usize> {
        let leaves = self.within(from, to);
        let shown = leaves.iter().flat_map(|p| p.laid.rows.iter().map(move |r| (p, r))).flat_map(|(p, r)| r.pieces.iter().flat_map(move |q| q.offs.iter().map(move |o| p.from + o))).filter(|o| (from..to).contains(o));
        let bare = leaves.iter().filter(|p| p.laid.bare).map(|p| p.from + p.laid.rows[0].to - 1).filter(|o| (from..to).contains(o));
        let (mut before, mut behind) = (None, None);
        for o in shown.chain(bare) {
            if o < at { before = before.max(Some(o)) } else if behind.is_none_or(|b| o < b) { behind = Some(o) }
        }
        behind.or(before)
    }

    /// The place in the file that is nearest to x in a row, and the row there is if that one is not.
    pub fn at_row(&self, row: usize, x: f64, insert: bool) -> Option<usize> {
        let (p, r) = self.row(row).or_else(|| self.row(self.row_count().checked_sub(1)?))?;
        if p.laid.bare {
            return Some(p.from + r.to - !insert as usize);
        }
        let pieces = &r.pieces[r.margin..];
        let Some(last) = pieces.last() else { return Some(p.from + if r.pieces.is_empty() { r.from } else { r.to }) };
        for q in pieces {
            if let Some(i) = (0..q.offs.len()).find(|i| x < q.xs[i + 1]) {
                return Some(p.from + q.offs[i]);
            }
        }
        Some(p.from + if insert { r.to } else { *last.offs.last()? })
    }

    /// Where the link leads that is drawn at a point of the page.
    pub fn link_at(&self, x: f64, y: f64) -> Option<Link> {
        self.links.iter().rfind(|l| self.rects(l.from, l.to).iter().any(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)).cloned()
    }

    /// What to draw a frame around for a link: its words, or the picture that it is.
    pub fn frames(&self, from: usize, to: usize) -> Vec<Rect> {
        let Some(p) = self.leaf(from).filter(|p| p.laid.drawn) else { return self.rects(from, to) };
        let before = self.links.iter().filter(|l| l.from >= p.from && l.from < from).count();
        let image = p.laid.ground.iter().filter_map(|d| if let Deco::Image(_, r) = d { Some(*r) } else { None }).nth(before);
        image.map(|r| Rect { y: r.y + p.y, ..r }).into_iter().collect()
    }

    /// Where the first title of the page begins.
    pub fn first_title(&self) -> Option<usize> {
        self.placed.iter().find(|p| matches!(p.kind, Kind::Heading(_))).map(|p| p.from)
    }

    /// What one is at, comments on and steps over as one: a paragraph, a title or an item, and in code and
    /// tables a line. From its first place to behind its last.
    pub fn stop(&self, s: &str, at: usize) -> (usize, usize) {
        let Some(p) = self.leaf(at) else { return (0, s.len()) };
        match p.kind {
            _ if p.laid.drawn => (p.from, p.from + p.laid.rows.last().map_or(0, |r| r.to)),
            Kind::Code { .. } | Kind::Raw | Kind::Table | Kind::Line { .. } => (line_start(s, at), line_end(s, at)),
            _ => (p.from, p.from + p.laid.rows.last().map_or(0, |r| r.to)),
        }
    }

    /// In the words of a comment: the place so many rows from one, or the one that is nearest to a point.
    pub fn in_said(&self, number: usize, from: Option<(usize, i64)>, point: (f64, f64)) -> Option<usize> {
        let (p, rows): (&Placed, Vec<&Piece>) = self.placed.iter().find_map(|p| {
            let all: Vec<&Piece> = p.laid.said.iter().filter(|q| q.0 == number).map(|q| &q.1).collect();
            (!all.is_empty()).then_some((p, all))
        })?;
        let (row, x) = match from {
            Some((at, by)) => {
                let row = rows.iter().rposition(|q| q.offs[0] <= at)?;
                let x = rows[row].offs.iter().position(|o| *o == at).map_or(rows[row].xs[rows[row].offs.len()], |i| rows[row].xs[i]);
                (row.checked_add_signed(by as isize).filter(|r| *r < rows.len())?, x)
            }
            None => (rows.iter().position(|q| point.1 < p.y + q.base + 7.0 * self.u).unwrap_or(rows.len() - 1), point.0),
        };
        let q = rows[row];
        let n = q.offs.len();
        let i = (0..n).find(|i| x < (q.xs[*i] + q.xs[i + 1]) / 2.0);
        // Behind the last letter of a row, unless the next one goes on there.
        Some(i.map_or(if rows.get(row + 1).is_some_and(|o| o.offs[0] == q.offs[n - 1] + 1) { q.offs[n - 1] } else { q.offs[n - 1] + 1 }, |i| q.offs[i]))
    }

    /// The comment whose box is at a point of the page, and where the box of one is.
    pub fn box_of(&self, is: impl Fn(usize, &Rect) -> bool) -> Option<(usize, Rect)> {
        self.placed.iter().flat_map(|p| p.laid.boxes.iter().map(move |(i, r)| (*i, Rect { y: r.y + p.y, ..*r }))).find(|(i, r)| is(*i, r))
    }

    /// Whether a place is in text that Markdown reads, and not in code or what is shown as it is written.
    pub fn prose(&self, at: usize) -> bool {
        self.leaf(at).is_none_or(|p| matches!(p.kind, Kind::Text | Kind::Heading(_) | Kind::Blank))
    }

    /// Where the table begins that a place is in.
    pub fn table(&self, at: usize) -> Option<usize> {
        self.leaf(at).filter(|p| p.kind == Kind::Table && at <= p.from + p.laid.rows.last().map_or(0, |r| r.to)).map(|p| p.from)
    }

    /// The task whose box is at x in a row, as the place where its line begins.
    pub fn box_at(&self, row: usize, x: f64) -> Option<usize> {
        let (p, r) = self.row(row)?;
        let tasks = p.laid.task && std::ptr::eq(r, p.laid.rows.first()?);
        (tasks && x < r.x && x > r.x - 26.0 * self.u).then_some(p.from)
    }

    pub fn row_at(&self, y: f64) -> usize {
        let Some(p) = self.placed.partition_point(|p| p.y <= y).checked_sub(1).map(|i| &self.placed[i]) else { return 0 };
        (p.above + p.laid.rows.iter().take_while(|r| p.y + r.y <= y).count()).max(1) - 1
    }

    /// Where a row begins, and where the next one does: what hangs under it is between.
    pub fn span(&self, row: usize) -> (f64, f64) {
        let top = |n: usize| self.row(n).map(|(p, r)| p.y + r.y);
        (top(row).unwrap_or(0.0), top(row + 1).unwrap_or(self.height))
    }

    /// If this is the first row of a part of the page: whether nothing that one sees stands in it before this place.
    pub fn leads(&self, row: usize, at: usize) -> Option<bool> {
        let (p, r) = self.row(row).filter(|(p, _)| p.above == row)?;
        Some(r.pieces.iter().flat_map(|q| &q.offs).all(|o| p.from + o >= at))
    }

    pub fn row_count(&self) -> usize {
        self.placed.last().map_or(0, |p| p.above + p.laid.rows.len())
    }

    /// Whole lines of the file, from the margin to the right edge and without gaps.
    pub fn band(&self, from: usize, to: usize) -> Option<Rect> {
        let rows = self.within(from, to).iter().flat_map(|p| p.laid.rows.iter().map(move |r| (p, r)));
        let mut rows = rows.filter(|(p, r)| p.from + r.to >= from && p.from + r.from <= to).map(|(p, r)| (p.y + r.y, p.y + r.y + r.h));
        let (y, first) = rows.next()?;
        let end = rows.next_back().map_or(first, |r| r.1);
        Some(Rect { x: 14.0 * self.u, y, w: self.right() - 2.0 * self.u, h: end - y })
    }

    /// The mark at the far left that says where one is. In code of one line it is as high as the box of that.
    pub fn mark(&self, from: usize, to: usize) -> Option<Rect> {
        let r = self.band(from, to)?;
        let p = self.leaf(from)?;
        let one = matches!(p.kind, Kind::Code { fenced, closed } if p.laid.rows.len() == 1 + fenced as usize + closed as usize);
        let ground = p.laid.ground.iter().find_map(|d| if let Deco::Fill(g, ..) = d { Some(*g) } else { None }).filter(|_| one);
        let (y, h) = ground.map_or((r.y, r.h), |g| (p.y + g.y, g.h));
        Some(Rect { x: r.x, y, w: 3.0 * self.u, h })
    }

    /// The boxes of all comments, down the page.
    pub fn said_boxes(&self) -> Vec<(usize, Rect)> {
        self.placed.iter().flat_map(|p| p.laid.boxes.iter().map(move |(i, r)| (*i, Rect { y: r.y + p.y, ..*r }))).collect()
    }

    /// The mark at the far left beside the box of a comment.
    pub fn beside(&self, number: usize) -> Option<Rect> {
        let r = self.box_of(|i, _| i == number)?.1;
        Some(Rect { x: 14.0 * self.u, w: 3.0 * self.u, ..r })
    }

    /// The commands of the block for a shell that a place is in, as they are written, and where it begins and ends on the
    /// page. Not of one that is not closed: more may follow.
    pub fn shell(&self, s: &str, at: usize) -> Option<(String, f64, f64)> {
        let p = self.leaf(at)?;
        let Kind::Code { fenced: true, closed: true } = p.kind else { return None };
        // From its first line to its last, the same that is drawn.
        let lines: Vec<&str> = s.get(p.from..p.from + p.laid.rows.last()?.to)?.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
        let (open, body) = (lines.first()?, lines.get(1..lines.len() - 1)?);
        // In a list or a quote the block is set in, and that is not part of the command.
        let mark = open.trim_start_matches([' ', '>']);
        let inset = open.len() - mark.len();
        if !["sh", "bash", "zsh", "shell"].contains(&mark.trim_start_matches(['`', '~']).split_whitespace().next()?) {
            return None;
        }
        let all: Vec<&str> = body.iter().map(|l| &l[l.bytes().take(inset).take_while(|b| b" >".contains(b)).count()..]).collect();
        let last = p.laid.rows.last()?;
        Some((all.join("\n"), p.y, p.y + last.y + last.h)).filter(|c| !c.0.trim().is_empty())
    }

    /// Whether what is at a place is wider than the page.
    pub fn wide(&self, at: usize) -> bool {
        self.leaf(at).is_some_and(|p| p.laid.room > 0.0)
    }

    /// Where a part of the file is shown.
    pub fn rects(&self, from: usize, to: usize) -> Vec<Rect> {
        let mut out = vec![];
        for (p, r) in self.within(from, to).iter().flat_map(|p| p.laid.rows.iter().map(move |r| (p, r))) {
            if p.from + r.to < from || p.from + r.from >= to {
                continue;
            }
            let mut any = false;
            for q in &r.pieces {
                let shown: Vec<usize> = (0..q.offs.len()).filter(|i| (from..to).contains(&(p.from + q.offs[*i]))).collect();
                if let (Some(a), Some(b)) = (shown.first(), shown.last()) {
                    out.push(Rect { x: q.xs[*a], y: p.y + r.y, w: q.xs[b + 1] - q.xs[*a], h: r.h });
                    any = true;
                }
            }
            if !any && r.pieces.is_empty() && p.from + r.from >= from {
                out.push(Rect { x: r.x, y: p.y + r.y, w: 7.0 * self.u, h: r.h });
            }
        }
        out
    }

    /// What each row of the terminal says, for a page that is printed as pictures on rows so high. What reads that skips
    /// a row with nothing, so an empty line is said with the mark before the words behind it.
    pub fn words(&self, s: &str, high: f64, rows: usize) -> Vec<String> {
        // The line separator of Unicode.
        let mark = char::from_u32(0x2028).unwrap_or(' ');
        let mut out = vec![String::new(); rows];
        let (mut empty, mut any) = (false, false);
        for p in &self.placed {
            let row = |r: &Row| {
                let of = |q: &Piece| -> String { q.offs.iter().filter_map(|o| s[p.from + o..].chars().next()).map(|c| if c == '\n' { ' ' } else { c }).collect() };
                (p.y + r.y + r.h / 2.0, 0.0, r.pieces.iter().map(of).collect::<Vec<_>>().join("  "))
            };
            // The labels of a diagram too, and what is said about it.
            let mut all: Vec<(f64, f64, String)> = p.laid.told.iter().map(|t| (p.y + t.1, t.0, t.2.clone())).chain(p.laid.rows.iter().filter(|r| r.h > 0.0).map(row)).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
            for (i, (y, _, text)) in all.iter().enumerate() {
                if text.trim().is_empty() {
                    empty |= !p.laid.drawn;
                    continue;
                }
                let Some(line) = out.get_mut((y / high) as usize) else { break };
                if i > 0 && (all[i - 1].0 - y).abs() < 1.0 && !line.is_empty() {
                    *line += "  ";
                } else if !line.is_empty() {
                    line.push(mark);
                }
                if empty && any {
                    line.push(mark);
                }
                *line += text;
                (empty, any) = (false, true);
            }
        }
        out
    }

    // ---- drawing ----

    /// The rows of which a view that begins at top shows no more than the feet of the letters and the lines under them. The
    /// view goes by rows of the terminal, on which those of the page do not lie. With the last row of a part goes all of it, as the
    /// line under a title and the edge of a table.
    pub fn past(&self, top: f64) -> Vec<(f64, f64)> {
        let cut = self.between(top, top).iter().filter(|p| !p.laid.drawn && p.y < top && p.y + p.laid.height > top);
        cut.flat_map(|p| p.laid.rows.iter().enumerate().filter_map(move |(i, r)| {
            let base = r.pieces.iter().map(|q| q.base).reduce(f64::max)?;
            let last = p.laid.rows[i + 1..].iter().all(|r| r.pieces.is_empty());
            let end = if last { p.laid.boxes.iter().map(|b| b.1.y).filter(|y| *y > r.y).fold(p.laid.height, f64::min) } else { r.y + r.h };
            (p.y + base - 0.25 * (base - r.y) < top && p.y + end > top).then_some((p.y + if last { 0.0 } else { r.y }, p.y + end))
        })).collect()
    }

    /// What a strip shows, as a number: the same number is the same picture.
    pub fn sign(&self, top: f64, high: f64, over: &Over) -> u64 {
        let Over { band, picked, found, notes, cursor, frames, past } = over;
        let mut h = DefaultHasher::new();
        past.iter().filter(|p| p.0 < top + high && p.1 > top).for_each(|p| [p.0 - top, p.1 - top].map(f64::to_bits).hash(&mut h));
        band.filter(|r| r.y < top + high && r.y + r.h > top).map(|r| [r.y - top, r.h].map(f64::to_bits)).hash(&mut h);
        for p in self.between(top, top + high).iter().filter(|p| p.y - 4.0 < top + high && p.bars_to.max(p.y + p.laid.height) + 4.0 > top) {
            (p.key, (p.y - top).to_bits(), p.bars_to.to_bits()).hash(&mut h);
        }
        found.iter().filter(|r| r.y < top + high && r.y + r.h > top).for_each(|r| [r.x, r.y - top, r.w].map(f64::to_bits).hash(&mut h));
        notes.iter().filter(|(r, _)| r.y < top + high && r.y + r.h > top).for_each(|(r, on)| ([r.x, r.y - top, r.w].map(f64::to_bits), on).hash(&mut h));
        frames.iter().filter(|r| r.y - 4.0 < top + high && r.y + r.h + 4.0 > top).for_each(|r| [r.x, r.y - top, r.w, r.h].map(f64::to_bits).hash(&mut h));
        for r in picked.iter().copied().chain(cursor.map(|c| c.0)).filter(|r| r.y < top + high && r.y + r.h > top) {
            [r.x, r.y - top, r.w, r.h].map(f64::to_bits).hash(&mut h);
        }
        cursor.filter(|c| c.0.y < top + high && c.0.y + c.0.h > top).map(|c| c.1).hash(&mut h);
        h.finish()
    }

    /// The page from top on, so high, as red, green, blue and alpha.
    pub fn strip(&self, top: f64, high: usize, over: &Over) -> Vec<u8> {
        let Over { band, picked, found, notes, cursor, frames, past } = over;
        let gone = |r: &Rect| past.iter().any(|p| r.y > p.0 - 1.0 && r.y + r.h < p.1 + 1.0);
        let (w, h) = (self.width as usize, high as f64);
        let mut px = vec![0u8; w * high * 4];
        // SAFETY: the context writes into px, which is that large and lives longer.
        let ctx = unsafe { CGBitmapContextCreate(px.as_mut_ptr().cast(), w, high, 8, w * 4, Some(&self.space), CGImageAlphaInfo::PremultipliedLast.0) };
        let Some(ctx) = ctx else { return px };
        let fill = |r: Rect, k: Rgb, round: f64| {
            CGContext::set_rgb_fill_color(Some(&ctx), k.0 as f64 / 255.0, k.1 as f64 / 255.0, k.2 as f64 / 255.0, 1.0);
            self.path(&ctx, r, top, h, round);
            CGContext::fill_path(Some(&ctx));
        };
        let tone = |r: Rect, k: Rgb, round: f64| {
            let [red, green, blue, a] = glass(k);
            CGContext::set_rgb_fill_color(Some(&ctx), red, green, blue, a);
            self.path(&ctx, r, top, h, round);
            CGContext::fill_path(Some(&ctx));
        };
        let near: Vec<&Placed> = self.between(top, top + h).iter().filter(|p| p.y - 4.0 < top + h && p.bars_to.max(p.y + p.laid.height) + 4.0 > top).collect();
        for p in &near {
            for x in &p.bars {
                fill(Rect { x: *x, y: p.y, w: 3.0 * self.u, h: p.bars_to - p.y }, lead()[0], 0.0);
            }
            for d in &p.laid.ground {
                match d {
                    Deco::Fill(r, ..) | Deco::Frame(r, ..) if gone(&Rect { y: r.y + p.y, ..*r }) => {}
                    Deco::Fill(r, k, round) => tone(Rect { y: r.y + p.y, ..*r }, *k, *round),
                    Deco::Frame(r, k, round) => {
                        let [red, green, blue, a] = glass(*k);
                        CGContext::set_rgb_stroke_color(Some(&ctx), red, green, blue, a);
                        CGContext::set_line_width(Some(&ctx), self.u / 2.0 + 0.5);
                        self.path(&ctx, Rect { y: r.y + p.y, ..*r }, top, h, *round);
                        CGContext::stroke_path(Some(&ctx));
                    }
                    _ => {}
                }
            }
        }
        if let Some(r) = band {
            fill(*r, lead()[0], 1.5 * self.u);
        }
        for (r, on) in notes.iter().filter(|n| !gone(&n.0)) {
            CGContext::set_alpha(Some(&ctx), if *on { 0.34 } else { 0.18 });
            fill(Rect { x: r.x - self.u, w: r.w + 2.0 * self.u, ..*r }, lead()[2], 2.0 * self.u);
            CGContext::set_alpha(Some(&ctx), 1.0);
            fill(Rect { x: r.x - self.u, y: r.y + r.h - 1.5 * self.u, w: r.w + 2.0 * self.u, h: 1.2 * self.u }, lead()[2], 0.0);
        }
        picked.iter().for_each(|r| fill(*r, PICKED, 0.0));
        // What is selected is around a picture and behind a diagram, and hides neither.
        for (p, d) in near.iter().flat_map(|p| p.laid.ground.iter().map(move |d| (p, d))) {
            match d {
                Deco::Image(i, r) => {
                    let at = CGRect { origin: CGPoint { x: r.x, y: h - (r.y + p.y - top) - r.h }, size: CGSize { width: r.w, height: r.h } };
                    CGContext::draw_image(Some(&ctx), at, Some(i));
                }
                Deco::Diagram(d) => self.draw_diagram(&ctx, d, top - p.y, h),
                _ => {}
            }
        }
        for r in frames.iter().filter(|r| !gone(r)) {
            let k = lead()[2];
            CGContext::set_rgb_stroke_color(Some(&ctx), k.0 as f64 / 255.0, k.1 as f64 / 255.0, k.2 as f64 / 255.0, 1.0);
            CGContext::set_line_width(Some(&ctx), 1.5 * self.u);
            self.path(&ctx, Rect { x: r.x - 3.0 * self.u, w: r.w + 6.0 * self.u, ..*r }, top, h, 4.0 * self.u);
            CGContext::stroke_path(Some(&ctx));
        }
        found.iter().filter(|r| !gone(r)).for_each(|r| fill(Rect { x: r.x - self.u, y: r.y + 1.5 * self.u, w: r.w + 2.0 * self.u, h: r.h - 3.0 * self.u }, FOUND, 3.0 * self.u));
        let at = cursor.map(|(r, block)| (Rect { y: r.y + self.u, h: r.h - 2.0 * self.u, ..r }, block));
        // Under the block of the cursor is nothing else, so that it has its full colour.
        if let Some((r, true)) = at {
            fill(r, BG, 0.0);
        }
        if let Some((r, false)) = at {
            fill(Rect { x: r.x - self.u, w: 2.0 * self.u, ..r }, lead()[2], 0.0);
        }
        for p in &near {
            for q in p.laid.rows.iter().flat_map(|r| &r.pieces).chain(&p.laid.bullet).chain(&p.laid.words).chain(p.laid.said.iter().map(|q| &q.1)) {
                if !past.iter().any(|a| (a.0..a.1).contains(&(p.y + q.base))) {
                    self.draw(&ctx, q, p.y - top, h);
                }
            }
        }
        drop(ctx);
        // The letter under the cursor is dark on it, whatever its own colour is.
        if let Some((r, true)) = at {
            let clip = |v: f64, most: usize| (v.round().max(0.0) as usize).min(most);
            for y in clip(r.y - top, high)..clip(r.y + r.h - top, high) {
                for p in px[(y * w + clip(r.x, w)) * 4..(y * w + clip(r.x + r.w, w)) * 4].chunks_exact_mut(4) {
                    let ink = ((p[0].max(p[1]).max(p[2]) as f64 - 60.0) / 140.0).clamp(0.0, 1.0);
                    for (v, (on, off)) in p.iter_mut().zip([(BG.0, lead()[2].0), (BG.1, lead()[2].1), (BG.2, lead()[2].2)]) {
                        *v = (on as f64 * ink + off as f64 * (1.0 - ink)) as u8;
                    }
                }
            }
        }
        px
    }

    fn draw(&self, ctx: &CGContext, q: &Piece, down: f64, h: f64) {
        let c = Some(ctx);
        let place = || CGContext::set_text_position(c, q.x, h - (q.base + down));
        if !q.rainbow {
            place();
            // SAFETY: a line and a context, both alive.
            return unsafe { q.ct.draw(ctx) };
        }
        let k: Vec<f64> = lead().iter().flat_map(|c| [c.0 as f64 / 255.0, c.1 as f64 / 255.0, c.2 as f64 / 255.0, 1.0]).collect();
        let at = [0.0, 0.4, 0.8];
        // SAFETY: three colours of four numbers, and three places.
        let g = unsafe { CGGradient::with_color_components(Some(&self.space), k.as_ptr(), at.as_ptr(), 3) };
        let all = CGGradientDrawingOptions::DrawsBeforeStartLocation | CGGradientDrawingOptions::DrawsAfterEndLocation;
        let end = q.xs.last().copied().unwrap_or(q.x);
        // Each font of the line by itself: a second clip leaves only what lies in the first one too, which is nothing.
        // SAFETY: a line has runs, and the font of a run is a CTFont that lives as long as the run.
        let runs = unsafe { CFRetained::cast_unchecked::<CFArray<CTRun>>(q.ct.glyph_runs()) };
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

    /// Core Graphics counts from the bottom.
    fn path(&self, ctx: &CGContext, r: Rect, top: f64, h: f64, round: f64) {
        let r = CGRect { origin: CGPoint { x: r.x, y: h - (r.y - top) - r.h }, size: CGSize { width: r.w, height: r.h } };
        let round = round.min(r.size.width / 2.0).min(r.size.height / 2.0).max(0.0);
        // SAFETY: no transform.
        let p = unsafe { CGPath::with_rounded_rect(r, round, round, ptr::null()) };
        CGContext::begin_path(Some(ctx));
        CGContext::add_path(Some(ctx), Some(&p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_places_at_once_are_those_one_by_one() {
        for text in ["", "a", "office waffle fjord -> != <=", "Ägypten naïve e\u{301}te\u{301}", "🙂 a 👩‍👩‍👧 b 🇩🇪🇬🇷 c", "שלום and مرحبا بكم 12", "日本語 and かな", "a\u{ad}b\u{200b}c\tq", "नमस्ते क्षत्रिय"] {
            for size in [15.0, 34.0] {
                let mut p = Page::new(4000, 2.0);
                let st = Style::default();
                let all: Vec<Letter> = text.char_indices().map(|(i, c)| (c, i, st)).collect();
                for q in p.measure(&all, size, 3000.0, false, 0.0, 0.0, 40.0) {
                    let mut at = 0;
                    let units: Vec<isize> = text.chars().map(|c| { at += c.len_utf16() as isize; at - c.len_utf16() as isize }).collect();
                    let one: Vec<f64> = units.iter().chain([&at]).map(|u| unsafe { q.ct.offset_for_string_index(*u, ptr::null_mut()) }).collect();
                    assert!(q.xs.iter().zip(&one).all(|(a, b)| (a - b).abs() < 0.01) && q.xs.len() == one.len(), "{text:?}: {:?} and {one:?}", q.xs);
                }
            }
        }
    }

    #[test]
    fn each_letter_of_a_title_is_drawn() {
        let mut bad = vec![];
        for level in 1..=6 {
            for words in ["Plain words", "Emoji 🙂 here", "日本語 here", "Emoji 🙂 and 日本語 here", "🙂", "👩‍👩‍👧 🇩🇪 and שלום", "a `b` 🙂"] {
                let s = format!("{} {words}\n\nend\n", "#".repeat(level));
                let mut p = Page::new(1600, 2.0);
                p.show(&s, Eye { cursor: s.len() - 1, insert: false, reads: true, shut: false }, &[]);
                let w = p.width as usize;
                let px = p.strip(0.0, p.height as usize, &Over::default());
                let at = &p.placed[0];
                for q in at.laid.rows.iter().flat_map(|r| &r.pieces) {
                    for (o, x) in q.offs.iter().zip(q.xs.windows(2)) {
                        let c = s[*o..].chars().next().expect("a letter");
                        let (from, to) = (x[0].min(x[1]) as usize, x[0].max(x[1]) as usize);
                        // The parts of an emoji of several letters have no width of their own.
                        if c == ' ' || to < from + 2 {
                            continue;
                        }
                        let base = (at.y + q.base) as usize;
                        let ink: Vec<&[u8]> = (base - 16..base).flat_map(|y| px[(y * w + from) * 4..(y * w + to) * 4].chunks_exact(4)).filter(|k| k[3] > 200).collect();
                        // With the three colours no letter is grey, and an emoji keeps its own yellow.
                        let grey = ink.iter().all(|k| k[0].abs_diff(k[1]) < 12 && k[1].abs_diff(k[2]) < 12);
                        let yellow = ink.iter().any(|k| k[0] > 200 && k[1] > 140 && k[2] < 120);
                        if ink.is_empty() || q.rainbow && grey || c == '🙂' && !yellow {
                            bad.push(format!("{c:?} of {level} {words:?}"));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "not drawn: {bad:#?}");
    }
}
