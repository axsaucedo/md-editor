// Spike 1: the finished page of a Markdown file, edited with Vim's keys. The engine holds the text
// and does the keys, page.rs lays it out, and this is what is between them and the terminal.
mod code;
mod comments;
mod field;
mod lists;
mod page;
mod term;

use comments::{Comment, Comments};
use engine::{Editor, Key, cells};
use field::{Did, Field, fit};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use page::{Eye, Marks, Over, Page, Rect};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};
use term::{In, ROWS, Size, Tty};

/// The column that j and k aim for after a $.
const END: usize = 2147483647;

struct App {
    ed: Editor,
    file: PathBuf,
    saved: String,
    page: Page,
    size: Size,
    /// The first row of the terminal that the page shows.
    top: i64,
    marks: Marks,
    /// The key that came last, if it is one that goes along a line and nothing waits for more.
    along: Option<Key>,
    /// j and k go by the rows one sees.
    by_row: bool,
    /// Where j and k aim for, in pixels.
    want: Option<f64>,
    says: String,
    quit: bool,
    /// Whether what was searched for is lit.
    lit: bool,
    comments: Comments,
    /// The comment that ]c went to.
    chosen: Option<usize>,
    /// The comment that is being typed.
    ask: Option<Ask>,
    /// What was typed into one that Escape left, and where.
    aside: Option<(usize, String)>,
    /// The rows under the page, the last one says where we are, and the cursor in them.
    foot: (Vec<String>, Option<(usize, usize)>),
    /// Where the mouse went down: the place in the file, on the screen, and the link there.
    back: Vec<Back>,
    press: Option<(usize, f64, f64, Option<String>)>,
    /// The file for the comments of every page, if one was named.
    notes: Option<PathBuf>,
    clicked: (Option<Instant>, f64, f64, u32),
}

/// A page that a link led away from: where the cursor was, and how far down the page.
struct Back {
    file: PathBuf,
    at: usize,
    top: i64,
}

struct Ask {
    field: Field,
    /// The part of the page, and the words that are there.
    about: Comment,
    /// The one that is changed, if it is not a new one.
    was: Option<Comment>,
}

/// The rows a comment has at most. In more it scrolls.
const HIGH: usize = 6;

impl App {
    fn new(file: PathBuf, text: String, size: Size, notes: Option<PathBuf>) -> App {
        let comments = Comments::new(&file, notes.clone(), Editor::new(&text).lines().join("\n").as_str());
        let page = Page::new(size.cols * size.cell.0, size.unit());
        let mut a = App { ed: Editor::new(&text), file, saved: text, page, size, top: 0, marks: Marks::One, along: None, by_row: true, want: None, says: String::new(), quit: false, lit: false, comments, chosen: None, ask: None, aside: None, foot: (vec![], None), back: vec![], notes, press: None, clicked: (None, 0.0, 0.0, 0) };
        a.show();
        a
    }

    fn offset(&self, line: usize, byte: usize) -> usize {
        self.ed.lines()[..line - 1].iter().map(|l| l.len() + 1).sum::<usize>() + byte
    }

    fn cursor(&self) -> usize {
        let (l, b) = self.ed.cursor();
        self.offset(l, b)
    }

    fn insert(&self) -> bool {
        matches!(self.ed.mode().chars().next(), Some('i' | 'R'))
    }

    fn shown(&self) -> i64 {
        (self.size.rows as i64 - 1).max(1)
    }

    /// Lay out what is there now, and bring the cursor into view.
    fn show(&mut self) {
        // The lines and not the text, which cannot say whether an empty line at its end is one.
        let text = self.ed.lines().join("\n");
        let eye = Eye { cursor: self.cursor(), insert: self.insert(), marks: self.marks };
        self.page.show(&text, eye);
        self.settle();
        self.comments.follow(&text);
        self.foot = self.lay_foot();
        let Some((_, r, _)) = self.page.find(self.cursor()) else { return };
        let high = self.size.cell.1 as f64;
        let (a, b) = ((r.y / high) as i64, ((r.y + r.h) / high) as i64);
        // A comment lies over the last rows of the page.
        let room = self.room();
        let last = (self.page.height / high).ceil() as i64 - room;
        self.top = self.top.max(b + 3 - room).min(a - 2).min(last.max(self.top.min(last))).max(0);
        if a < self.top || b >= self.top + room {
            self.top = (a - 2).max(0);
        }
    }

    fn room(&self) -> i64 {
        (self.shown() + 1 - self.foot.0.len().max(1) as i64).max(1)
    }

    fn over(&self) -> Over {
        let on = self.comment();
        let notes = self.comments.all.iter().enumerate().filter(|(_, c)| c.to > c.from);
        let mut notes: Vec<(Rect, bool)> = notes.flat_map(|(i, c)| self.page.rects(c.from, c.to).into_iter().map(move |r| (r, Some(i) == on))).collect();
        if let Some(Ask { about, was: None, .. }) = &self.ask {
            notes.extend(self.page.rects(about.from, about.to).into_iter().map(|r| (r, true)));
        }
        let cursor = self.page.find(self.cursor()).map(|c| (c.1, !self.insert())).filter(|_| self.ed.command_line().is_none());
        Over { picked: self.picked(), found: self.found(), notes, cursor }
    }

    // ---- comments ----

    /// The comment that the cursor is on.
    fn comment(&self) -> Option<usize> {
        let at = self.cursor();
        self.chosen.filter(|i| self.comments.all.get(*i).is_some_and(|c| (c.from..=c.to).contains(&at))).or_else(|| self.comments.at(at))
    }

    /// The part of the file from the first to the last place that is selected.
    fn selected(&self) -> Option<(usize, usize)> {
        let s = self.ed.selection()?;
        let (a, b) = if s.start <= s.cursor { (s.start, s.cursor) } else { (s.cursor, s.start) };
        let end = &self.ed.lines()[b.0 - 1];
        Some(match s.mode {
            'V' => (self.offset(a.0, 0), self.offset(b.0, end.len())),
            _ => (self.offset(a.0, a.1), self.offset(b.0, b.1 + end[b.1.min(end.len())..].chars().next().map_or(0, char::len_utf8))),
        })
    }

    /// Enter: a comment on what is selected, or on the paragraph, or the one that is there is changed.
    fn ask(&mut self) {
        let picked = self.selected();
        let was = if picked.is_some() { None } else { self.comment().map(|i| self.comments.all[i].clone()) };
        let about = was.clone().unwrap_or_else(|| {
            let (from, to) = picked.unwrap_or_else(|| self.page.block(self.cursor()));
            let most = self.ed.lines().iter().map(|l| l.len() + 1).sum::<usize>() - 1;
            let to = to.min(most);
            let new = |from: usize, to: usize| Comment { from, to, says: String::new(), quote: self.comments.words(from, to) };
            // Only marks are selected: then it is about the paragraph, and what is typed next is not taken for commands.
            let block = self.page.block(self.cursor());
            Some(new(from, to)).filter(|c| !c.quote.is_empty()).unwrap_or_else(|| new(block.0, block.1.min(most)))
        });
        if about.quote.trim().is_empty() {
            self.says = "there are no words here to comment on".into();
            return;
        }
        let aside = self.aside.take_if(|a| a.0 == about.from).map(|a| a.1);
        self.ask = Some(Ask { field: Field::new(aside.unwrap_or_else(|| about.says.clone()), true), about, was });
    }

    /// A key for the comment that is being typed.
    fn answer(&mut self, k: &str) {
        let wide = self.size.cols.saturating_sub(4).max(8);
        let Some(mut ask) = self.ask.take() else { return };
        match ask.field.key(k, wide) {
            Did::Edited => {
                self.ask = Some(ask);
                return;
            }
            Did::Enter => {
                let empty = ask.field.text.trim().is_empty();
                let new = Comment { says: ask.field.text.trim().into(), ..ask.about.clone() };
                self.says = match (self.comments.keep(ask.was.as_ref(), new.clone()), empty, ask.was.is_some()) {
                    (Err(e), ..) => {
                        // It is not lost: the box stays.
                        self.ask = Some(ask);
                        e
                    }
                    (_, true, false) => String::new(),
                    (_, true, true) => "the comment is gone".into(),
                    _ => format!("kept in {}", self.comments.file.file_name().unwrap_or_default().to_string_lossy()),
                };
                if self.ask.is_some() {
                    return;
                }
                self.chosen = self.comments.all.iter().position(|c| c.from == new.from && c.says == new.says);
            }
            Did::Leave => {
                if ask.field.text.trim() != ask.about.says.trim() {
                    self.says = "not kept: Enter on the same place has your words again".into();
                    self.aside = Some((ask.about.from, ask.field.text));
                }
            }
        }
        if self.ed.selection().is_some() {
            self.ed.key(Key::Esc);
        }
    }

    /// To the next comment, or the one before.
    fn step(&mut self, on: bool) {
        let here = self.comment();
        self.chosen = self.comments.next(self.cursor(), here, on);
        match self.chosen {
            Some(i) => self.go(self.comments.all[i].from),
            None => self.says = "no comments here: select something and press Enter".into(),
        }
    }

    // ---- links ----

    /// Where the link leads that the cursor is on.
    fn link(&self, at: usize) -> Option<String> {
        self.page.links.iter().rfind(|l| (l.from..l.to).contains(&at)).map(|l| l.leads.clone())
    }

    /// Open what a link leads to: a page here, anything else outside, as ph view does.
    fn follow(&mut self, leads: &str) {
        let (path, name) = leads.split_once('#').unwrap_or((leads, ""));
        if path.contains("://") || path.starts_with("mailto:") {
            return self.outside(leads);
        }
        let back = Back { file: self.file.clone(), at: self.cursor(), top: self.top };
        if !path.is_empty() {
            let from = std::path::absolute(&self.file).unwrap_or(self.file.clone());
            // The trial works on copies under a folder that has their whole paths, and copies what a link leads to.
            let trial = std::env::var_os("TRY").map(PathBuf::from);
            let real = trial.as_ref().and_then(|t| from.strip_prefix(t).ok()).map_or(from.clone(), |p| PathBuf::from("/").join(p));
            let to = real.parent().unwrap_or("/".as_ref()).join(path.replace("%20", " "));
            let Ok(to) = std::fs::canonicalize(&to) else {
                self.says = format!("there is no {path}");
                return;
            };
            if !to.extension().is_some_and(|e| ["md", "markdown"].iter().any(|x| e == *x)) {
                return self.outside(&to.to_string_lossy());
            }
            let mut file = to.clone();
            if let Some(t) = trial {
                file = t.join(to.strip_prefix("/").unwrap_or(&to));
                if !file.exists() {
                    let _ = std::fs::create_dir_all(file.parent().unwrap_or(&t));
                    if let Err(e) = std::fs::copy(&to, &file) {
                        self.says = format!("{path}: {e}");
                        return;
                    }
                }
            }
            if !self.load(&file) {
                return;
            }
        }
        let text = self.ed.lines().join("\n");
        match page::title(&text, name).filter(|_| !name.is_empty()) {
            Some(at) => {
                self.go(at);
                self.aim(at, 1);
            }
            None if !name.is_empty() => self.says = format!("there is no title #{name}"),
            None => {}
        }
        self.back.push(back);
    }

    /// Lay out the page and bring a place of it so many rows below the top.
    fn aim(&mut self, at: usize, below: i64) {
        self.show();
        if let Some((_, r, _)) = self.page.find(at) {
            self.top = ((r.y / self.size.cell.1 as f64) as i64 - below).max(0);
        }
    }

    /// Another file in place of this one, which must have been written.
    fn load(&mut self, file: &std::path::Path) -> bool {
        if self.ed.text() != self.saved {
            self.says = "not written yet: :w writes, then the link opens".into();
            return false;
        }
        let text = match std::fs::read_to_string(file) {
            Ok(t) => t,
            Err(e) => {
                self.says = format!("{}: {e}", file.display());
                return false;
            }
        };
        let new = App::new(file.into(), text, self.size, self.notes.clone());
        let was = std::mem::replace(self, new);
        (self.marks, self.by_row, self.back) = (was.marks, was.by_row, was.back);
        true
    }

    /// To the page that a link was followed from.
    fn return_back(&mut self) {
        let Some(b) = self.back.pop() else { return };
        if b.file != self.file && !self.load(&b.file) {
            self.back.push(b);
            return;
        }
        let most = self.ed.lines().iter().map(|l| l.len() + 1).sum::<usize>() - 1;
        self.go(b.at.min(most));
        self.show();
        self.top = b.top;
    }

    fn outside(&mut self, what: &str) {
        let with = std::env::var("PH_VIEW_OPEN").unwrap_or("open".into());
        let ok = std::process::Command::new(&with).arg(what).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
        self.says = match ok {
            Ok(_) => format!("opened {what}"),
            Err(e) => format!("cannot run {with}: {e}"),
        };
    }

    /// To the next link on the page, or the one before.
    fn step_link(&mut self, on: bool) {
        let at = self.cursor();
        let links = &self.page.links;
        let next = if on { links.iter().find(|l| l.from > at).or(links.first()) } else { links.iter().rfind(|l| l.to <= at).or(links.last()) };
        let Some((from, to)) = next.map(|l| (l.from, l.to)) else {
            self.says = "no links on this page".into();
            return;
        };
        // On its first word, and not on the bracket before it.
        let words = page::plain(&self.ed.lines().join("\n"));
        self.go(words.iter().map(|w| w.1).find(|w| (from..to).contains(w)).unwrap_or(from));
    }

    /// Whether the cursor is on a letter that is on the page, or on a line that has none.
    fn seen(&self) -> bool {
        let (line, byte) = self.ed.cursor();
        let from = self.offset(line, 0);
        self.page.near(from + byte, from, from + self.ed.lines()[line - 1].len()).is_none_or(|n| n == from + byte)
    }

    /// Where the marks are hidden also under the cursor, it does not stay on one: the same key goes on
    /// until it is on something that is seen, and after any other key the next letter has it.
    fn settle(&mut self) {
        let along = self.along.take();
        if self.marks != Marks::Typing || self.insert() || self.ed.command_line().is_some() || !self.ed.unfinished_command().is_empty() || self.ed.recording().is_some() {
            return;
        }
        for _ in 0..200 {
            let (Some(k), was) = (along, self.ed.cursor()) else { break };
            let text = &self.ed.lines()[was.0 - 1];
            let from = self.offset(was.0, 0);
            if text.is_empty() || self.page.near(from + was.1, from, from + text.len()) == Some(from + was.1) {
                return;
            }
            self.ed.key(k);
            if self.ed.cursor() == was {
                break;
            }
        }
        let (line, byte) = self.ed.cursor();
        let from = self.offset(line, 0);
        let to = self.page.near(from + byte, from, from + self.ed.lines()[line - 1].len());
        if let Some(to) = to.filter(|to| *to != from + byte) {
            // Behind a $ the next j still goes to the end of its row.
            if self.ed.wanted_column() == END {
                self.want = Some(f64::MAX);
            }
            self.go(to);
        }
    }

    /// What was searched for, in the part that is seen, also while it is typed.
    fn found(&self) -> Vec<Rect> {
        let typed = self.ed.command_line().filter(|c| c.starts_with(['/', '?']) && c.len() > 1);
        if typed.is_none() && !self.lit {
            return vec![];
        }
        let high = self.size.cell.1 as f64;
        let row = |y: i64| self.page.at_row(self.page.row_at(y as f64 * high), 0.0, false).unwrap_or(0);
        let line = |at: usize| self.ed.text().get(..at).map_or(1, |t| t.matches('\n').count() + 1);
        let (first, last) = (line(row(self.top)), line(row(self.top + self.shown())));
        self.ed.matches(typed.as_deref().map(|t| &t[1..]), first, last).iter().flat_map(|m| {
            let at = self.offset(m.0, 0);
            self.page.rects(at + m.1, at + m.2)
        }).collect()
    }

    /// The parts of the file that are selected.
    fn picked(&self) -> Vec<Rect> {
        let Some(s) = self.ed.selection() else { return vec![] };
        let (a, b) = if s.start <= s.cursor { (s.start, s.cursor) } else { (s.cursor, s.start) };
        let lines = self.ed.lines();
        let mut out = vec![];
        let columns = |p: (usize, usize)| cells(&lines[p.0 - 1]).find(|c| c.0 >= p.1).map_or((p.1, p.1), |c| (c.1, c.1 + c.2 - 1));
        let (ca, cb) = (columns(s.start), columns(s.cursor));
        if s.mode == 'V' {
            return self.page.band(self.offset(a.0, 0), self.offset(b.0, lines[b.0 - 1].len())).into_iter().collect();
        }
        for l in a.0..=b.0 {
            let text = &lines[l - 1];
            let next = |i: usize| i + text[i.min(text.len())..].chars().next().map_or(0, char::len_utf8);
            let (from, to) = match s.mode {
                'v' => (if l == a.0 { a.1 } else { 0 }, if l == b.0 { next(b.1) } else { text.len() }),
                _ => {
                    let (left, right) = (ca.0.min(cb.0), if self.ed.wanted_column() == END { END } else { ca.1.max(cb.1) });
                    let mut of = cells(text).filter(|c| c.1 + c.2 > left && c.1 <= right).map(|c| c.0);
                    let Some(first) = of.next() else { continue };
                    (first, next(of.last().unwrap_or(first)))
                }
            };
            let at = self.offset(l, 0);
            out.extend(self.page.rects(at + from, at + to.max(from + 1)));
        }
        out
    }

    // ---- keys ----

    /// Bring the cursor to a place in the file by keys that Vim has for it, so that the engine stays as it is.
    fn go(&mut self, to: usize) {
        let (mut line, mut start) = (1, 0);
        while line < self.ed.lines().len() && start + self.ed.lines()[line - 1].len() < to {
            start += self.ed.lines()[line - 1].len() + 1;
            line += 1;
        }
        let byte = (to - start).min(self.ed.lines()[line - 1].len());
        let from = self.ed.cursor().0;
        let far = line.abs_diff(from);
        if self.insert() {
            (0..far).for_each(|_| self.ed.key(if line > from { Key::Down } else { Key::Up }));
            self.ed.key(Key::Home);
            let n = self.ed.lines()[line - 1][..byte].chars().count();
            (0..n).for_each(|_| self.ed.key(Key::Right));
            return;
        }
        let mut keys = String::new();
        if far > 0 {
            keys = format!("{far}{}", if line > from { 'j' } else { 'k' });
        }
        let column = cells(&self.ed.lines()[line - 1]).find(|c| c.0 >= byte).map_or(0, |c| c.1);
        keys += &format!("{}|", column + 1);
        keys.chars().for_each(|c| self.ed.key(Key::Char(c)));
    }

    /// Up or down by rows of the page.
    fn by_rows(&mut self, n: i64) {
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let x = if self.ed.wanted_column() == END { f64::MAX } else { self.want.unwrap_or(r.x) };
        let to = (row as i64 + n).clamp(0, self.page.row_count() as i64 - 1) as usize;
        if to != row && let Some(at) = self.page.at_row(to, x, self.insert()) {
            self.go(at);
        }
        self.want = Some(x);
    }

    /// The view goes up or down, and the cursor stays where it is as long as that is seen.
    fn scroll(&mut self, by: i64) {
        let high = self.size.cell.1 as f64;
        let last = (self.page.height / high).ceil() as i64 - self.shown();
        self.top = (self.top + by).clamp(0, last.max(0));
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let (from, to) = (self.page.row_at((self.top + 3) as f64 * high), self.page.row_at((self.top + self.shown() - 4) as f64 * high));
        let to = if row < from && self.top > 0 { from } else if row > to && self.top < last { to } else { return };
        let x = self.want.unwrap_or(r.x);
        if let Some(at) = self.page.at_row(to, x, self.insert()) {
            self.go(at);
        }
        self.want = Some(x);
    }

    /// Put in what was pasted, as it is: no line of it begins a list or an indent of its own.
    fn paste(&mut self, text: &str) {
        if let Some(a) = &mut self.ask {
            return a.field.insert(text);
        }
        let typing = self.insert();
        if !typing {
            if self.ed.command_line().is_some() || !self.ed.unfinished_command().is_empty() || self.ed.mode() != "n" {
                return;
            }
            self.ed.key(Key::Char('a'));
        }
        for c in text.replace("\r\n", "\n").replace('\r', "\n").chars() {
            match c {
                '\n' => {
                    self.ed.key(Key::Enter);
                    while self.ed.cursor().1 > 0 {
                        self.ed.key(Key::Backspace);
                    }
                }
                '\t' => self.ed.key(Key::Tab),
                c if c.is_control() => {}
                c => self.ed.key(Key::Char(c)),
            }
        }
        if !typing {
            self.ed.key(Key::Esc);
        }
    }

    /// The keys that are about the screen, which the engine has not. Says whether this was one.
    fn screen(&mut self, k: &str, waits: &str) -> bool {
        let count = waits.trim_end_matches('z').parse::<i64>().ok();
        if waits.ends_with('z') {
            let Some((_, r, _)) = self.page.find(self.cursor()) else { return false };
            let (at, room) = ((r.y / self.size.cell.1 as f64) as i64, self.shown());
            let top = match k {
                "t" | "\r" => at - 2,
                "z" | "." => at - room / 2,
                "b" | "-" => at + 4 - room,
                _ => return false,
            };
            self.ed.key(Key::Esc);
            self.top = top.max(0);
            return true;
        }
        let high = self.size.cell.1 as f64;
        let row = |y: i64| self.page.row_at(y as f64 * high);
        let to = match k {
            "\x05" | "\x19" => {
                if !waits.is_empty() {
                    self.ed.key(Key::Char('g'));
                    self.ed.key(Key::Esc);
                }
                self.scroll(count.unwrap_or(1) * if k == "\x05" { 1 } else { -1 });
                return true;
            }
            "H" if waits.is_empty() => row(self.top + if self.top > 0 { 3 } else { 0 }),
            "M" if waits.is_empty() => row(self.top + self.shown() / 2),
            "L" if waits.is_empty() => row(self.top + self.shown() - 4),
            "\x0c" if waits.is_empty() => {
                self.lit = false;
                return true;
            }
            _ => return false,
        };
        if let Some(at) = self.page.at_row(to, 0.0, false) {
            self.go(at);
        }
        true
    }

    fn key(&mut self, k: &str) {
        self.says.clear();
        if self.ask.is_some() {
            return self.answer(k);
        }
        let mode = self.ed.mode();
        let moves = matches!(mode.chars().next(), Some('n' | 'v' | 'V' | '\u{16}')) && self.ed.recording().is_none();
        let waits = self.ed.unfinished_command();
        let digits = waits.trim_end_matches('g');
        let plain = digits.chars().all(|c| c.is_ascii_digit()) && waits.len() <= digits.len() + 1;
        let g = plain && waits.ends_with('g');
        let half = self.shown() / 2;
        let rows = match k {
            "j" | "\x1b[B" if moves && plain && (self.by_row || g) => Some(1),
            "k" | "\x1b[A" if moves && plain && (self.by_row || g) => Some(-1),
            "\x1b[B" if self.insert() && self.by_row => Some(1),
            "\x1b[A" if self.insert() && self.by_row => Some(-1),
            "\x04" if moves && plain => Some(half),
            "\x15" if moves && plain => Some(-half),
            "\x06" if moves && plain => Some(half * 2),
            "\x02" if moves && plain => Some(-half * 2),
            _ => None,
        };
        if let Some(n) = rows {
            let count = digits.parse::<i64>().unwrap_or(1).min(10_000);
            // The engine waits for the rest of the command. A g and an Esc end that, and nothing else.
            if !waits.is_empty() && !self.insert() {
                if !g {
                    self.ed.key(Key::Char('g'));
                }
                self.ed.key(Key::Esc);
            }
            self.by_rows(if n.abs() == 1 { n * count } else { n });
            return;
        }
        if moves && waits.is_empty() && k == "\t" {
            self.marks = self.marks.next();
            return;
        }
        // Enter is one line down in Vim, which j does too. With :Rows it is that again.
        if moves && waits.is_empty() && k == "\r" && self.by_row && self.ed.command_line().is_none() {
            // What the cursor is on says what Enter does. The comment that ]c went to comes before a link in it.
            let link = self.link(self.cursor()).filter(|_| mode == "n" && self.chosen.is_none_or(|c| self.comment() != Some(c)));
            return match link {
                Some(l) => self.follow(&l),
                None => self.ask(),
            };
        }
        if mode == "n" && moves && k == "\x7f" && waits.is_empty() && self.by_row && !self.back.is_empty() {
            return self.return_back();
        }
        if moves && matches!((k, &*waits), ("x", "g") | ("l", "]" | "[")) {
            self.ed.key(Key::Esc);
            return match (k, &*waits) {
                _ if mode != "n" => {}
                ("x", _) => match self.link(self.cursor()) {
                    Some(l) => self.follow(&l),
                    None => self.says = "no link under the cursor".into(),
                },
                (_, way) => self.step_link(way == "]"),
            };
        }
        if moves && k == "c" && matches!(&*waits, "]" | "[") {
            self.ed.key(Key::Esc);
            if mode != "n" {
                // Escape has ended what waits, or the selection.
                self.says = "comments are walked in normal mode".into();
                return;
            }
            return self.step(waits == "]");
        }
        if moves && self.screen(k, &waits) {
            return;
        }
        self.want = None;
        let normal = mode == "n" && waits.chars().all(|c| c.is_ascii_digit()) && self.ed.command_line().is_none();
        let own = match k {
            "o" | "O" if normal => self.open(k.chars().next().unwrap_or('o')),
            "\r" if mode == "i" => self.enter(),
            "\x7f" if mode == "i" => self.backspace(),
            "\t" if mode == "i" => self.shift(true),
            "\x1b[Z" if mode == "i" => self.shift(false),
            _ => false,
        };
        if own {
            return;
        }
        if normal && matches!(k, "/" | "?" | "n" | "N" | "*" | "#") {
            self.lit = true;
        }
        let keys: Vec<Key> = match k {
            "\x1b" => vec![Key::Esc],
            "\r" => vec![Key::Enter],
            "\x7f" => vec![Key::Backspace],
            "\t" => vec![Key::Tab],
            "\x1b[i" => vec![Key::Ctrl('i')],
            "\x1b[A" => vec![Key::Up],
            "\x1b[B" => vec![Key::Down],
            "\x1b[C" => vec![Key::Right],
            "\x1b[D" => vec![Key::Left],
            "\x1b[H" => vec![Key::Home],
            "\x1b[F" => vec![Key::End],
            "\x1b[3~" => vec![Key::Delete],
            "\x1bb" => vec![Key::CtrlLeft],
            "\x1bf" => vec![Key::CtrlRight],
            "\x1b\x7f" => vec![Key::Ctrl('w')],
            _ if k.starts_with("\x1b[") => vec![],
            _ => k.chars().map(|c| match c {
                '\x1b' => Key::Esc,
                '\0'..='\x1f' => Key::Ctrl((c as u8 | 64) as char),
                _ => Key::Char(c),
            }).collect(),
        };
        for k in keys {
            self.ed.key(k);
            self.host();
            let goes = matches!(k, Key::Left | Key::Right | Key::Backspace | Key::Char('h' | 'l' | 'w' | 'b' | 'e' | 'W' | 'B' | 'E' | ' '));
            self.along = (goes && moves && waits.chars().all(|c| c.is_ascii_digit())).then_some(k);
        }
    }

    /// Lines after a colon that the engine leaves to us.
    fn host(&mut self) {
        while let Some(line) = self.ed.host_line().map(str::to_string) {
            let (name, force) = line.trim().strip_suffix('!').map_or((line.trim(), false), |n| (n, true));
            let mut ok = true;
            let there = std::fs::read_to_string(&self.file).ok();
            if matches!(name, "w" | "wq" | "x") && !force && there.is_some_and(|t| t != self.saved) {
                (self.says, ok) = ("the file has changed on the disk: :w! writes over it".into(), false);
            } else if matches!(name, "w" | "wq" | "x") {
                let text = self.ed.text();
                match std::fs::write(&self.file, &text) {
                    Ok(()) => {
                        self.says = "written".into();
                        self.saved = text;
                        // Its lines may have other numbers by now.
                        if let Err(e) = self.comments.write() {
                            self.says = e;
                        }
                    }
                    Err(e) => (self.says, ok) = (format!("not written: {e}"), false),
                }
            }
            match name {
                "q" if !force && self.ed.text() != self.saved => (self.says, ok) = ("not written yet: :w writes, :q! leaves without".into(), false),
                "q" | "wq" | "x" => self.quit = ok,
                "w" => {}
                "noh" | "nohlsearch" => self.lit = false,
                // Commands of one's own begin with a capital in Vim.
                "Rows" => self.by_row = !self.by_row,
                _ => (self.says, ok) = (format!("no such command here: {line}"), false),
            }
            self.ed.host_done(ok);
        }
    }

    fn mouse(&mut self, b: u32, x: f64, y: f64, press: bool) {
        match b {
            64 => self.scroll(-3),
            65 => self.scroll(3),
            _ if self.ask.is_some() => {}
            0 if press && self.ed.command_line().is_none() && self.ed.unfinished_command().is_empty() => {
                let row = self.page.row_at(y + (self.top * self.size.cell.1 as i64) as f64);
                if self.ed.mode() == "n" && let Some(at) = self.page.box_at(row, x) {
                    return self.tick(at);
                }
                let (when, a, b, n) = self.clicked;
                let again = when.is_some_and(|t| t.elapsed() < Duration::from_millis(400)) && (x - a).hypot(y - b) < 12.0;
                self.clicked = (Some(Instant::now()), x, y, if again { n + 1 } else { 1 });
                if self.ed.selection().is_some() {
                    self.ed.key(Key::Esc);
                }
                // Before the cursor goes there: its marks come, and the words move.
                let link = self.page.link_at(x, y + (self.top * self.size.cell.1 as i64) as f64);
                if let Some(at) = self.page.at_row(row, x, self.insert()) {
                    self.go(at);
                    self.want = None;
                    self.press = Some((at, x, y, link));
                    // Two clicks take the word, three the line.
                    if self.ed.mode() == "n" && again {
                        let keys = if self.clicked.3 == 2 { "viw" } else { "V" };
                        keys.chars().for_each(|c| self.ed.key(Key::Char(c)));
                        self.press = None;
                    }
                }
            }
            0 => {
                // One click on a link opens it. A second one or a drag takes words.
                let link = self.press.take().and_then(|p| p.3).filter(|_| self.ed.mode() == "n" && self.clicked.3 == 1);
                if let Some(l) = link {
                    self.follow(&l);
                }
            }
            // With the button down over the page: visual mode, from where it went down.
            32 => {
                let Some((from, a, b, _)) = self.press else { return };
                if self.ed.selection().is_none() {
                    if (x - a).hypot(y - b) < 6.0 {
                        return;
                    }
                    if self.insert() {
                        self.ed.key(Key::Esc);
                    }
                    self.go(from);
                    self.ed.key(Key::Char('v'));
                }
                let row = self.page.row_at((y + (self.top * self.size.cell.1 as i64) as f64).max(0.0));
                if let Some(at) = self.page.at_row(row, x, false) {
                    self.go(at);
                    self.want = None;
                }
            }
            _ => {}
        }
    }

    /// The rows under the page: what one types into, or the comment that the cursor is on, and where we are.
    fn lay_foot(&mut self) -> (Vec<String>, Option<(usize, usize)>) {
        const GREY: &str = "\x1b[38;2;143;138;163m";
        const PINK: &str = "\x1b[38;2;255;94;135m";
        const INK: &str = "\x1b[38;2;220;217;230m";
        let (cols, on) = (self.size.cols, self.comment());
        let (last, at) = self.status();
        let head = |what: &str, quote: &str, keys: &str| {
            let short: String = quote.chars().map(|c| if c.is_control() { ' ' } else { c }).take(cols.saturating_sub(what.chars().count() + keys.chars().count() + 10).min(50)).collect();
            let left = format!("{what} on \"{}\"", short.trim_end());
            let gap = cols.saturating_sub(left.chars().count() + keys.chars().count() + 3).max(1);
            format!("{PINK} \u{2503}{GREY}{left}{}{keys} ", " ".repeat(gap))
        };
        let high = HIGH.min(self.size.rows.saturating_sub(4)).max(1);
        if let Some(a) = &mut self.ask {
            let (rows, (y, x)) = a.field.show(cols.saturating_sub(4).max(8), high);
            let what = if a.was.is_some() { "change the comment" } else { "comment" };
            let keys = if a.was.is_some() { "Enter keeps it, empty removes it  Esc leaves" } else { "Enter keeps it  alt+Enter new line  Esc leaves" };
            let mut all = vec![head(what, &a.about.quote, keys)];
            all.extend(rows.iter().map(|r| format!("{PINK} \u{2503}{INK}{}", fit(r, cols.saturating_sub(3)))));
            return (all, Some((y + 1, x + 2)));
        }
        let Some(c) = on.filter(|_| self.ed.command_line().is_none() && self.ed.mode() == "n").map(|i| &self.comments.all[i]) else { return (vec![last], at.map(|x| (0, x))) };
        let n = format!("comment {} of {}", on.unwrap_or(0) + 1, self.comments.all.len());
        let (rows, _) = Field::new(c.says.clone(), true).from_top(cols.saturating_sub(4).max(8), high);
        let mut all = vec![head(&n, &c.quote, "Enter changes it  ]c next  [c back")];
        all.extend(rows.iter().map(|r| format!("{PINK} \u{2503}{INK}{}", fit(r, cols.saturating_sub(3)))));
        all.push(last);
        (all, None)
    }

    fn status(&self) -> (String, Option<usize>) {
        if let Some(c) = self.ed.command_line() {
            let n = c.chars().count();
            return (format!("\x1b[38;2;220;217;230m{c}"), Some(n));
        }
        let name = match self.ed.mode().chars().next() {
            Some('i') => "INSERT",
            Some('R') => "REPLACE",
            Some('v') => "VISUAL",
            Some('V') => "V-LINE",
            Some('\u{16}') => "V-BLOCK",
            _ => "NORMAL",
        };
        let file = self.file.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
        let plus = if self.ed.text() == self.saved { "" } else { " [+]" };
        let says = if !self.says.is_empty() {
            self.says.clone()
        } else if let Some(m) = self.ed.message() {
            m.into()
        } else if let Some(c) = self.ed.recording() {
            format!("recording @{c}")
        } else {
            // How far down the cursor is, as Vim's ruler says it.
            let (n, all) = (self.ed.cursor().0, self.ed.lines().len());
            let link = self.link(self.cursor()).filter(|_| self.ed.mode() == "n");
            let few = match self.comments.all.len() {
                _ if self.ed.selection().is_some() => "Enter comments   ".into(),
                _ if link.is_some() => format!("Enter opens {}   ", link.unwrap_or_default().chars().take(self.size.cols / 3).collect::<String>()),
                _ if !self.back.is_empty() => "Backspace goes back   ".into(),
                0 => String::new(),
                1 => "]c  1 comment   ".into(),
                n => format!("]c  {n} comments   "),
            };
            format!("{few}Tab  marks: {}   {n}/{all}", self.marks.name())
        };
        let line = format!(" {name}  {file}{plus}  {}", self.ed.unfinished_command());
        let room = self.size.cols.saturating_sub(line.chars().count() + 1);
        let says: String = says.chars().take(room).collect();
        (format!("\x1b[1;38;2;176;112;255m {name}\x1b[0;38;2;143;138;163m{}{:>room$}", &line[1 + name.len()..], says), None)
    }
}

// ---- the terminal ----

static RESIZED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(s: libc::c_int) {
    if s == libc::SIGWINCH { &RESIZED } else { &STOP }.store(true, Relaxed);
}

struct Screen {
    tty: Tty,
    /// The pictures that are in the terminal: which strip, what it shows, its number.
    strips: HashMap<i64, (u64, u32)>,
    next: u32,
    tmp: PathBuf,
    old: Vec<(Instant, PathBuf)>,
}

impl Screen {
    fn draw(&mut self, a: &App) {
        let (wide, high) = (a.size.cols * a.size.cell.0, ROWS * a.size.cell.1);
        let over = a.over();
        let (mut s, mut after) = (String::new(), String::new());
        let strips = a.top.div_euclid(ROWS as i64)..=(a.top + a.shown() - 1).div_euclid(ROWS as i64);
        for n in strips.clone() {
            let top = n as f64 * high as f64;
            let sign = a.page.sign(top, high as f64, &over);
            if self.strips.get(&n).is_some_and(|s| s.0 == sign) {
                continue;
            }
            let id = self.next;
            self.next += 1;
            let file = self.tmp.join(format!("{id}.rgba"));
            let _ = std::fs::write(&file, a.page.strip(top, high, &over));
            s += &format!("\x1b_Ga=T,U=1,t=f,f=32,s={wide},v={high},i={id},c={},r={ROWS},q=2;{}\x1b\\", a.size.cols, term::b64(file.to_string_lossy().as_bytes()));
            if let Some((_, was)) = self.strips.insert(n, (sign, id)) {
                self.forget(was, &mut after);
            }
        }
        let gone: Vec<i64> = self.strips.keys().copied().filter(|n| !strips.contains(n)).collect();
        for n in gone {
            if let Some((_, was)) = self.strips.remove(&n) {
                self.forget(was, &mut after);
            }
        }
        s += "\x1b[?2026h\x1b[?25l";
        let (foot, at) = &a.foot;
        let first = a.size.rows - foot.len();
        for y in 0..first as i64 {
            let (n, r) = ((a.top + y).div_euclid(ROWS as i64), (a.top + y).rem_euclid(ROWS as i64));
            s += &format!("\x1b[{};1H{}", y + 1, term::place(self.strips[&n].1, r as usize, a.size.cols));
        }
        for (i, row) in foot.iter().enumerate() {
            s += &format!("\x1b[{};1H\x1b[0m{row}\x1b[0m\x1b[K", first + i + 1);
        }
        if let Some((y, x)) = at {
            s += &format!("\x1b[{};{}H\x1b[?25h", first + y + 1, x + 1);
        }
        s += "\x1b[?2026l";
        self.tty.write(&(s + &after));
        self.old.retain(|(at, f)| {
            let keep = at.elapsed() < Duration::from_secs(2);
            if !keep {
                let _ = std::fs::remove_file(f);
            }
            keep
        });
    }

    fn forget(&mut self, id: u32, after: &mut String) {
        *after += &term::delete(id);
        self.old.push((Instant::now(), self.tmp.join(format!("{id}.rgba"))));
    }
}

fn run(file: PathBuf, text: String, notes: Option<PathBuf>) -> Result<(), String> {
    let mut tty = Tty::open().map_err(|e| format!("no terminal: {e}"))?;
    let (size, shows) = tty.ask();
    if !shows {
        return Err("this terminal shows no pictures. Try it in Ghostty, or in ph inside Ghostty.".into());
    }
    for s in [libc::SIGWINCH, libc::SIGHUP, libc::SIGTERM] {
        // SAFETY: the handler only sets a flag.
        unsafe { libc::signal(s, on_signal as *const () as libc::sighandler_t) };
    }
    let tmp = std::env::temp_dir().join(format!("one-page-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    tty.write("\x1b[?1049h\x1b[?25l\x1b[?1002h\x1b[?1006h\x1b[?1016h\x1b[?2004h\x1b[>1u");
    let mut a = App::new(file, text, size, notes);
    let mut s = Screen { tty, strips: HashMap::new(), next: 1, tmp, old: vec![] };
    s.draw(&a);
    while !a.quit && !STOP.load(Relaxed) && s.tty.wait(500) {
        if RESIZED.swap(false, Relaxed) {
            let (size, _) = s.tty.ask();
            a.size = size;
            a.page = Page::new(size.cols * size.cell.0, size.unit());
            let mut after = String::new();
            for (_, (_, id)) in std::mem::take(&mut s.strips) {
                s.forget(id, &mut after);
            }
            s.tty.write(&after);
            a.show();
            s.draw(&a);
        }
        let events = s.tty.events();
        if events.is_empty() {
            // An agent may have answered one, or taken it away.
            if a.ask.is_none() && a.comments.refresh() {
                a.show();
                s.draw(&a);
            }
            continue;
        }
        for e in events {
            match e {
                In::Key(k) => a.key(&k),
                In::Paste(t) => a.paste(&t),
                In::Mouse(b, x, y, press) => a.mouse(b, x, y, press),
            }
            a.show();
            if a.quit {
                break;
            }
        }
        s.draw(&a);
    }
    let mut after = String::new();
    for (_, (_, id)) in std::mem::take(&mut s.strips) {
        s.forget(id, &mut after);
    }
    s.tty.write(&(after + "\x1b[<u\x1b[?2004l\x1b[?1016l\x1b[?1006l\x1b[?1002l\x1b[?25h\x1b[?1049l"));
    let _ = std::fs::remove_dir_all(&s.tmp);
    Ok(())
}

// ---- without a terminal, to check it ----

fn png(mut px: Vec<u8>, w: usize, h: usize) -> Option<Vec<u8>> {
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

/// Keys as Vim writes them, <Esc>, as a terminal sends them.
fn typed(s: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        let known = rest.find('>').filter(|_| c == '<').and_then(|e| {
            let k = match &rest[1..e] {
                "Esc" => "\x1b".into(),
                "CR" => "\r".into(),
                "BS" => "\x7f".into(),
                "Tab" => "\t".into(),
                "S-Tab" => "\x1b[Z".into(),
                "Del" => "\x1b[3~".into(),
                "Up" => "\x1b[A".into(),
                "Down" => "\x1b[B".into(),
                "Left" => "\x1b[D".into(),
                "Right" => "\x1b[C".into(),
                "C-i" => "\x1b[i".into(),
                n if n.starts_with("C-") && n.len() == 3 => char::from(n.as_bytes()[2] & 31).to_string(),
                _ => return None,
            };
            Some((k, e + 1))
        });
        let (k, n) = known.unwrap_or((c.to_string(), c.len_utf8()));
        out.push(k);
        rest = &rest[n..];
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let (mut file, mut keys, mut shot, mut out, mut each, mut marks) = (None, None, None, None, false, Marks::One);
    let (mut trace, mut lines, mut notes) = (false, false, None);
    let (mut cols, mut rows) = (100, 40);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--keys" => keys = args.next(),
            "--shot" => shot = args.next(),
            "--out" => out = args.next(),
            "--each" => each = true,
            // The file for the comments, as ph view has it.
            "--notes" => notes = args.next().map(PathBuf::from),
            "--trace" => trace = true,
            "--lines" => lines = true,
            "--marks" => marks = match args.next().as_deref() {
                Some("paragraph") => Marks::Paragraph,
                Some("typing") => Marks::Typing,
                _ => Marks::One,
            },
            "--size" => (cols, rows) = args.next().and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((100, 40)),
            _ => file = Some(PathBuf::from(a)),
        }
    }
    let Some(file) = file else {
        eprintln!("one-page FILE    [--keys KEYS --shot PNG --out FILE --size 100x40 --each] tries it without a terminal");
        std::process::exit(2);
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        // As in Vim, a name that is not there yet is a new file, which :w writes.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("{}: {e}", file.display());
            std::process::exit(1)
        }
    };
    let Some(keys) = keys else {
        if let Err(e) = run(file, text, notes) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    };
    let size = Size { cols, rows, cell: (16, 33) };
    let mut a = App::new(file, text, size, notes);
    a.marks = marks;
    a.by_row = !lines;
    a.show();
    let (mut times, mut hidden, mut beside, mut strips) = (vec![], 0, 0, HashMap::new());
    for k in typed(&keys) {
        let t = Instant::now();
        a.key(&k);
        a.show();
        let laid = t.elapsed();
        let over = a.over();
        let high = ROWS * 33;
        let mut drawn = 0;
        for n in a.top.div_euclid(ROWS as i64)..=(a.top + a.shown() - 1).div_euclid(ROWS as i64) {
            let sign = a.page.sign((n as usize * high) as f64, high as f64, &over);
            if strips.insert(n, sign) != Some(sign) {
                std::hint::black_box(a.page.strip((n as usize * high) as f64, high, &over));
                drawn += 1;
            }
        }
        if trace {
            // What Neovim is asked too, one line for each key.
            let text = a.ed.lines().join("\n").replace('\\', "\\\\").replace('\n', "\\n");
            println!("=\t{}\t{} {}\t{}\t{:.0}", a.ed.mode().replace('\u{16}', "^V"), a.ed.cursor().0, a.ed.cursor().1, text, a.page.height);
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        let bare = a.marks == Marks::Typing && !a.insert();
        // While a command waits for more the cursor is where it was, and in a line without letters anywhere.
        let seen = if bare { a.seen() || a.ed.recording().is_some() } else { a.page.find(a.cursor()).is_some_and(|c| c.2) };
        hidden += !seen as usize;
        // From the place in the file to the page and back is the same place. Marks in the margin are passed over,
        // and so are the place behind a line and the spaces before it.
        let row = a.page.find(a.cursor()).map(|c| (c.0, c.1.x));
        let back = row.and_then(|(row, x)| a.page.at_row(row, x, a.insert()));
        let margin = row.and_then(|(row, _)| a.page.at_row(row, 0.0, a.insert())).is_some_and(|text| a.cursor() < text);
        let (line, byte) = a.ed.cursor();
        let text = &a.ed.lines()[line - 1];
        let behind = byte >= text.len() || text[..byte].trim_matches([' ', '>']).is_empty() || lists::lead(text).is_some_and(|l| byte < l.words);
        let off = seen && !margin && !behind && !(bare && a.page.near(a.cursor(), a.cursor() - byte, a.cursor() - byte + text.len()).is_none()) && back != Some(a.cursor());
        beside += off as usize;
        if off {
            println!("{k:?} {} {:?} at {} comes back as {back:?} in {:?}", a.ed.mode(), a.ed.cursor(), a.cursor(), a.ed.lines()[line - 1]);
        }
        if each || !seen {
            println!("{k:?} {} {:?} {} laid {} in {:.1} ms, {drawn} strips, {:.1} ms{}", a.ed.mode(), a.ed.cursor(), a.ed.unfinished_command(), a.page.anew, laid.as_secs_f64() * 1000.0, times[times.len() - 1], if seen { String::new() } else { format!("  HIDDEN {:?}", &a.ed.lines()[a.ed.cursor().0.saturating_sub(3)..(a.ed.cursor().0 + 2).min(a.ed.lines().len())]) });
        }
        if a.quit {
            break;
        }
    }
    times.sort_by(f64::total_cmp);
    let at = |p: f64| times.get(((times.len() as f64 * p) as usize).min(times.len().max(1) - 1)).copied().unwrap_or(0.0);
    println!("{} keys, half in {:.1} ms, 95 of 100 in {:.1}, the slowest {:.1}; cursor on something hidden {hidden} times, beside its place {beside} times; {} {:?} {}", times.len(), at(0.5), at(0.95), at(1.0), a.ed.mode(), a.ed.cursor(), a.says);
    if let Some(f) = out {
        let _ = std::fs::write(f, a.ed.text());
    }
    if let Some(f) = shot {
        let (w, h) = (cols * 16, a.shown() as usize * 33);
        let px = a.page.strip((a.top * 33) as f64, h, &a.over());
        let _ = std::fs::write(f, png(px, w, h).unwrap_or_default());
    }
}
