// One page that is open: the engine holds its text and does the keys, page.rs lays it out, and here is
// what is between the two: the cursor on the page, the view, comments, links, and the row at the bottom.
use crate::code::{foreign, language};
use crate::comments::{Comment, Comments};
use crate::disk::{Disk, Guard, Left};
use crate::field::{Did, Field, fit};
use crate::page::{self, Eye, Marks, Over, Page, Rect, Said};
use crate::term::Size;
use rustvim_engine::{Editor, Key, cells};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// The column that j and k aim for after a $.
const END: usize = 2147483647;

/// What the program that opens a page asks for beside it.
#[derive(Default, Clone)]
pub struct With {
    /// A file with comments that are only shown.
    pub sent: Option<PathBuf>,
    /// The keys that close the page while one reads, each with a word for it.
    pub ends: Vec<(String, String)>,
    /// What Tab runs in place of the page.
    pub other: Option<String>,
}

pub struct App {
    pub ed: Editor,
    pub disk: Disk,
    /// The text as it is on the disk.
    pub saved: String,
    /// Only to read: the keys go over the page, and none of them changes it.
    pub locked: bool,
    /// From normal mode Escape goes back to reading. Not where the tests ask for Vim alone.
    pub layers: bool,
    /// Only to read, and i does not change that.
    pub fixed: bool,
    pub with: With,
    pub sent: Option<Comments>,
    /// The key that closed it, and the line.
    pub ended: Option<String>,
    /// The program that has the screen now, until it ends.
    pub lends: Option<String>,
    /// What was searched for last.
    sought: String,
    /// How one asked for it, for the next page that is no code.
    pub how: (bool, bool),
    /// In a locked page: the cursor is on a word, and not on the line as a whole.
    pub word: bool,
    /// How the command goes on that was refused: 2 for a motion, 1 for one more key. They are not commands of their own.
    pub eats: u8,
    /// Where words are kept that are not saved. The tests go without.
    pub guard: Option<Guard>,
    /// What "+ holds, once somebody has asked for it, and what the Mac said then.
    pub clip: Option<(String, String)>,
    /// Words for the clipboard. The terminal is asked to take them, since only it knows whose clipboard that is.
    pub copies: Option<String>,
    /// The key before this one.
    pub last: Option<Key>,
    /// Words of this page that were never saved, as long as nobody has said what becomes of them.
    pub left: Option<Left>,
    pub page: Page,
    pub size: Size,
    /// The first row of the terminal that the page shows.
    pub top: i64,
    pub marks: Marks,
    /// The key that came last, if it is one that goes along a line and nothing waits for more.
    pub along: Option<Key>,
    /// j and k go by the rows one sees.
    pub by_row: bool,
    /// Where j and k aim for, in pixels.
    pub want: Option<f64>,
    pub says: String,
    pub quit: bool,
    /// Whether what was searched for is lit.
    pub lit: bool,
    pub comments: Comments,
    /// The comment that ]c went to.
    pub chosen: Option<usize>,
    /// The comment that is being typed.
    pub ask: Option<Ask>,
    /// The row under the page, which says where we are, and the cursor in it.
    pub foot: (String, Option<usize>),
    /// Where the mouse went down: the place in the file, on the screen, and the link there.
    pub back: Vec<Back>,
    pub press: Option<(usize, f64, f64, Option<String>)>,
    /// The file for the comments of every page, if one was named.
    pub notes: Option<PathBuf>,
    pub clicked: (Option<Instant>, f64, f64, u32),
}

/// A page that a link led away from: where the cursor was, and how far down the page.
pub struct Back {
    pub file: PathBuf,
    pub at: usize,
    pub top: i64,
}

pub struct Ask {
    pub field: Field,
    /// The part of the page, and the words that are there.
    pub about: Comment,
    /// The one that is changed, if it is not a new one.
    pub was: Option<Comment>,
}

/// What the clipboard of the Mac holds.
fn clipboard() -> String {
    let out = std::process::Command::new("pbpaste").env("LC_ALL", "en_US.UTF-8").stderr(std::process::Stdio::null()).output();
    out.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Before the words of a comment that is still being typed.
const UNFINISHED: &str = "(unfinished) ";
const LOCKED: &str = "nothing is changed while you read: i goes to editing";
const OTHERS: &str = "somebody else has written this file: :w! writes over it, :e! takes theirs";

impl App {
    pub fn new(disk: Disk, text: String, size: Size, notes: Option<PathBuf>) -> App {
        let comments = Comments::new(&disk.path, notes.clone(), Editor::new(&text).lines().join("\n").as_str());
        let mut a = App { ed: Editor::new(&text), disk, saved: text, locked: false, layers: true, fixed: false, word: false, eats: 0, guard: None, clip: None, copies: None, last: None, left: None, page: Page::new(1, 1.0), size, how: (false, false), with: With::default(), sent: None, ended: None, lends: None, sought: String::new(), top: 0, marks: Marks::One, along: None, by_row: true, want: None, says: String::new(), quit: false, lit: false, comments, chosen: None, ask: None, foot: (String::new(), None), back: vec![], notes, press: None, clicked: (None, 0.0, 0.0, 0) };
        // Code and diffs are only to read.
        let code = language(&a.disk.path).is_some();
        (a.locked, a.fixed) = (code, code);
        a.resize(size);
        a
    }

    /// How one asked for it: to read, and whether i goes on to editing.
    pub fn open_to(&mut self, read: bool, fixed: bool) {
        self.how = (read, fixed);
        if self.page.code.is_none() {
            (self.locked, self.fixed) = (read, fixed);
        }
    }

    pub fn with(&mut self, with: With) {
        self.sent = with.sent.clone().map(|f| Comments::new(&self.disk.path, Some(f), &self.ed.lines().join("\n")));
        self.with = with;
        self.show();
    }

    pub fn resize(&mut self, size: Size) {
        self.size = size;
        self.page = Page::new(size.cols * size.cell.0, size.unit());
        self.page.code = language(&self.disk.path);
        self.page.dir = self.real().parent().unwrap_or("/".as_ref()).into();
        self.show();
    }

    /// Begin at a line, in the middle of the view.
    pub fn start(&mut self, line: usize) {
        if line > 1 {
            self.go(self.offset(line.min(self.ed.lines().len()), 0));
            self.aim(self.cursor(), self.shown() / 3);
        }
    }

    pub fn offset(&self, line: usize, byte: usize) -> usize {
        self.ed.lines()[..line - 1].iter().map(|l| l.len() + 1).sum::<usize>() + byte
    }

    pub fn cursor(&self) -> usize {
        let (l, b) = self.ed.cursor();
        self.offset(l, b)
    }

    pub fn insert(&self) -> bool {
        matches!(self.ed.mode().chars().next(), Some('i' | 'R'))
    }

    pub fn shown(&self) -> i64 {
        (self.size.rows as i64 - 1).max(1)
    }

    /// Lay out what is there now, and bring the cursor into view.
    pub fn show(&mut self) {
        // The lines and not the text, which cannot say whether an empty line at its end is one.
        let text = self.ed.lines().join("\n");
        self.comments.follow(&text);
        if let Some(s) = &mut self.sent {
            s.follow(&text);
        }
        // What is being typed goes with its place too.
        if let (Some(a), Some((from, to))) = (&mut self.ask, self.comments.drafted()) {
            (a.about.from, a.about.to) = (from, to);
        }
        self.land(&text);
        let eye = Eye { cursor: self.cursor(), insert: self.insert(), marks: self.way() };
        self.page.show(&text, eye, &self.said(&text));
        self.settle();
        self.foot = self.status();
        let Some((_, r, _)) = self.page.find(self.cursor()) else { return };
        let high = self.size.cell.1 as f64;
        // The comment on it is to be seen too.
        let on = self.on();
        let low = self.page.box_of(|i, _| Some(i) == on).map_or(r.y + r.h, |b| b.1.y + b.1.h);
        let (a, b) = ((r.y / high) as i64, (low.max(r.y + r.h) / high) as i64);
        let room = self.shown();
        let last = (self.page.height / high).ceil() as i64 - room;
        self.top = self.top.max(b + 3 - room).min(a - 2).min(last.max(self.top.min(last))).max(0);
        if a < self.top || a >= self.top + room {
            self.top = (a - 2).max(0);
        }
    }

    /// The comments as they stand on the page, in the order of the file, and behind them a new one that is being typed.
    fn said(&self, text: &str) -> Vec<Said> {
        let on = self.on();
        let end = |c: &Comment| c.from + text.get(c.from..c.to.min(text.len())).map_or(0, |t| t.trim_end().len().saturating_sub(1));
        let mut all: Vec<Said> = self.comments.all.iter().enumerate().map(|(i, c)| Said { at: if c.to > c.from { end(c) } else { usize::MAX }, text: c.says.clone(), on: Some(i) == on, caret: None, sent: false }).collect();
        if let Some(a) = &self.ask {
            let typed = Said { at: end(&a.about), text: a.field.text.clone(), on: true, caret: Some(a.field.caret()), sent: false };
            match on.filter(|_| a.was.is_some()) {
                Some(i) => all[i] = typed,
                None => all.push(typed),
            }
        }
        // Behind ours, whose numbers they do not change.
        all.extend(self.sent.iter().flat_map(|s| &s.all).map(|c| Said { at: if c.to > c.from { end(c) } else { usize::MAX }, text: c.says.clone(), on: false, caret: None, sent: true }));
        all
    }

    /// The number of the comment that is typed, or that the cursor is on.
    fn on(&self) -> Option<usize> {
        match &self.ask {
            Some(Ask { was: Some(w), .. }) => self.comments.all.iter().position(|c| c == w),
            Some(_) => Some(self.comments.all.len()),
            None => self.comment(),
        }
    }

    /// Marks have no place on a page that is only read.
    pub fn way(&self) -> Marks {
        if self.locked { Marks::Typing } else { self.marks }
    }

    pub fn over(&self) -> Over {
        let on = self.comment();
        // A comment on a whole line stands under it, and only one on some of its words has to say on which.
        let text = self.ed.lines().join("\n");
        let part = |c: &Comment| {
            let (from, to) = self.page.stop(&text, c.from);
            c.to > c.from && (self.page.near(from, from, to.max(from + 1)).is_some_and(|f| c.from > f) || c.to + 1 < to && text.get(c.to..to).is_some_and(|t| !t.trim().is_empty()))
        };
        let notes = self.comments.all.iter().enumerate().filter(|(_, c)| part(c));
        let mut notes: Vec<(Rect, bool)> = notes.flat_map(|(i, c)| self.page.rects(c.from, c.to).into_iter().map(move |r| (r, Some(i) == on))).collect();
        if let Some(Ask { about, was: None, .. }) = &self.ask
            && part(about)
        {
            notes.extend(self.page.rects(about.from, about.to).into_iter().map(|r| (r, true)));
        }
        let cursor = self.page.find(self.cursor()).map(|c| (c.1, !self.insert())).filter(|_| self.ed.command_line().is_none());
        let line = self.locked && !self.word && self.ed.selection().is_none();
        let band = line.then(|| self.stop()).and_then(|(from, to)| self.page.mark(from, to));
        Over { bare: false, band, picked: self.picked(), found: self.found(), notes, cursor: cursor.filter(|_| !line) }
    }

    // ---- comments ----

    /// The comment that the cursor is on.
    pub fn comment(&self) -> Option<usize> {
        let at = self.cursor();
        let chosen = self.chosen.filter(|i| self.comments.all.get(*i).is_some_and(|c| (c.from..=c.to).contains(&at)));
        chosen.or_else(|| {
            if !self.locked || self.word {
                return self.comments.at(at);
            }
            let (from, to) = self.stop();
            self.comments.all.iter().position(|c| c.to > c.from && (from..=to).contains(&c.from))
        })
    }

    /// The paragraph, title or item, or the line of code, that the cursor is in.
    fn stop(&self) -> (usize, usize) {
        self.page.stop(&self.ed.lines().join("\n"), self.cursor())
    }

    /// The part of the file from the first to the last place that is selected.
    pub fn selected(&self) -> Option<(usize, usize)> {
        let s = self.ed.selection()?;
        let (a, b) = if s.start <= s.cursor { (s.start, s.cursor) } else { (s.cursor, s.start) };
        let end = &self.ed.lines()[b.0 - 1];
        Some(match s.mode {
            'V' => (self.offset(a.0, 0), self.offset(b.0, end.len())),
            _ => (self.offset(a.0, a.1), self.offset(b.0, b.1 + end[b.1.min(end.len())..].chars().next().map_or(0, char::len_utf8))),
        })
    }

    /// Enter: a comment on what is selected, or on the paragraph, or the one that is there is changed.
    pub fn ask(&mut self) {
        let picked = self.selected();
        let was = if picked.is_some() { None } else { self.comment().map(|i| self.comments.all[i].clone()) };
        let about = was.clone().unwrap_or_else(|| {
            let (from, to) = picked.unwrap_or_else(|| self.stop());
            let new = |from: usize, to: usize| Comment { from, to, says: String::new(), quote: self.comments.words(from, to) };
            // Only marks are selected: then it is about the paragraph, and what is typed next is not taken for commands.
            // On a locked page there is always a line that has words, so that what is typed next is a comment.
            let all = self.stop();
            let text = self.ed.lines().join("\n");
            let near = self.beside(&text, all.0, true).or_else(|| self.beside(&text, all.0.wrapping_sub(1), false)).filter(|_| self.locked);
            let all = near.map_or(all, |at| self.page.stop(&text, at));
            Some(new(from, to)).filter(|c| !c.quote.is_empty()).unwrap_or_else(|| new(all.0, all.1))
        });
        if about.quote.trim().is_empty() {
            self.says = "there are no words here to comment on".into();
            return;
        }
        // One that was cut off, as by a closed pane, goes on where it was.
        let says = about.says.strip_prefix(UNFINISHED).unwrap_or(&about.says).to_string();
        self.ask = Some(Ask { field: Field::new(says, true), about, was });
    }

    /// A key for the comment that is being typed.
    pub fn answer(&mut self, k: &str) {
        let wide = self.size.cols.saturating_sub(4).max(8);
        let number = self.on().unwrap_or(0);
        let Some(mut ask) = self.ask.take() else { return };
        // Up and down go by the letters as they are drawn.
        if let Some(by) = [("\x1b[A", -1), ("\x1b[B", 1)].iter().find(|m| m.0 == k).map(|m| m.1)
            && let Some(at) = self.page.in_said(number, Some((ask.field.caret(), by)), (0.0, 0.0))
        {
            ask.field.put(at);
            self.ask = Some(ask);
            return;
        }
        match ask.field.key(k, wide) {
            Did::Edited => {
                // Whoever waits for the comments has this one too, whatever happens now.
                let says = format!("{UNFINISHED}{}", ask.field.text.trim());
                if let Err(e) = self.comments.draft(Some(Comment { says, ..ask.about.clone() }).filter(|_| !ask.field.text.trim().is_empty())) {
                    self.says = e;
                }
                self.ask = Some(ask);
                return;
            }
            // Escape keeps the words as Enter does: nothing that somebody typed gets lost. Only an empty one is taken away, and only by Enter.
            did => {
                if matches!(did, Did::Leave) && ask.field.text.trim().is_empty() {
                    let _ = self.comments.draft(None);
                    return self.end_selection();
                }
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
        }
        self.end_selection();
    }

    fn end_selection(&mut self) {
        if self.ed.selection().is_some() {
            self.ed.key(Key::Esc);
        }
    }

    /// To the next comment, or the one before.
    pub fn step(&mut self, on: bool) {
        let here = self.comment();
        self.chosen = self.comments.next(self.cursor(), here, on);
        match self.chosen {
            Some(i) => self.go(self.comments.all[i].from),
            None => self.says = "no comments here yet".into(),
        }
    }

    // ---- links ----

    /// Where the link leads that the cursor is on.
    pub fn link(&self, at: usize) -> Option<String> {
        self.page.links.iter().rfind(|l| (l.from..l.to).contains(&at)).map(|l| l.leads.clone())
    }

    /// The file itself: the trial works on copies under a folder that has their whole paths.
    fn real(&self) -> PathBuf {
        let from = std::path::absolute(&self.disk.path).unwrap_or(self.disk.path.clone());
        let trial = std::env::var_os("TRY").map(PathBuf::from);
        trial.and_then(|t| from.strip_prefix(t).ok().map(|p| PathBuf::from("/").join(p))).unwrap_or(from)
    }

    /// Open what a link leads to: a page here, anything else outside, as ph view does.
    pub fn follow(&mut self, leads: &str) {
        let (path, name) = leads.split_once('#').unwrap_or((leads, ""));
        if path.contains("://") || path.starts_with("mailto:") {
            return self.outside(leads);
        }
        let back = Back { file: self.disk.path.clone(), at: self.cursor(), top: self.top };
        if !path.is_empty() {
            // The trial copies what a link leads to.
            let trial = std::env::var_os("TRY").map(PathBuf::from);
            let to = self.real().parent().unwrap_or("/".as_ref()).join(path.replace("%20", " "));
            let Ok(to) = std::fs::canonicalize(&to) else {
                self.says = format!("there is no {path}");
                return;
            };
            if foreign(&to) || to.is_dir() {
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
        // In code #L12 is a line.
        let line = || name.strip_prefix('L')?.split('-').next()?.parse::<usize>().ok().map(|n| self.offset(n.clamp(1, self.ed.lines().len()), 0));
        let place = if self.page.code.is_some() { line() } else { page::title(&text, name) };
        match place.filter(|_| !name.is_empty()) {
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
    pub fn aim(&mut self, at: usize, below: i64) {
        self.show();
        if let Some((_, r, _)) = self.page.find(at) {
            self.top = ((r.y / self.size.cell.1 as f64) as i64 - below).max(0);
        }
    }

    /// Another file in place of this one, which must have been written.
    pub fn load(&mut self, file: &std::path::Path) -> bool {
        if self.ed.text() != self.saved {
            self.says = "not written yet: :w writes, then the link opens".into();
            return false;
        }
        let (disk, text) = match Disk::open(file.into()) {
            Ok(d) if file.exists() => d,
            Ok(_) => {
                self.says = format!("{} is gone", file.display());
                return false;
            }
            Err(e) => {
                self.says = e;
                return false;
            }
        };
        let new = App::new(disk, text, self.size, self.notes.clone());
        let was = std::mem::replace(self, new);
        (self.marks, self.by_row, self.back) = (was.marks, was.by_row, was.back);
        (self.how, self.layers) = (was.how, was.layers);
        self.with(was.with);
        if was.page.code.is_some() {
            self.open_to(was.how.0, was.how.1);
        } else if self.page.code.is_none() {
            (self.locked, self.fixed) = (was.locked, was.fixed);
        }
        self.watch(was.guard);
        true
    }

    // ---- words that are not saved ----

    /// Keep what is typed from here on, and ask about what was left behind.
    pub fn watch(&mut self, guard: Option<Guard>) {
        self.guard = guard;
        self.left = self.guard.as_ref().and_then(|g| g.left(&self.disk.path));
        if let Some(l) = self.left.take_if(|l| l.text == self.saved) {
            l.done();
        }
    }

    /// After every key, before it is on the screen: what one sees is kept.
    pub fn keep(&mut self) {
        let text = self.ed.text();
        if let Some(g) = &mut self.guard {
            g.keep(&self.disk.path, (text != self.saved && !self.quit).then_some(&text));
        }
    }

    /// Another text in place of this one, with the cursor in the same line.
    fn put(&mut self, text: &str) {
        let (line, _) = self.ed.cursor();
        self.ed = Editor::new(text);
        let line = line.min(self.ed.lines().len());
        self.go(self.offset(line, 0));
        self.want = None;
    }

    /// The page as somebody else has written it. The cursor stays on its words, those on their row of the screen, and
    /// what was searched for is still that.
    fn follow_page(&mut self, text: &str) {
        let (old, was) = (self.ed.lines().join("\n"), self.cursor());
        let row = |a: &App, at: usize| a.page.find(at).map(|f| (f.1.y / a.size.cell.1 as f64) as i64);
        let below = row(self, was).unwrap_or(0) - self.top;
        self.ed = Editor::new(text);
        if self.lit && !self.sought.is_empty() {
            self.sought.clone().chars().chain(['\r']).for_each(|c| self.ed.key(if c == '\r' { Key::Enter } else { Key::Char(c) }));
        }
        let new = self.ed.lines().join("\n");
        let same = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
        let tail = old.bytes().rev().zip(new.bytes().rev()).take(old.len().min(new.len()) - same).take_while(|(a, b)| a == b).count();
        let mut at = if was <= same { was } else if was >= old.len() - tail { was + new.len() - old.len() } else { same }.min(new.len());
        while !new.is_char_boundary(at) {
            at -= 1;
        }
        self.go(at);
        self.want = None;
        self.aim(at, below);
    }

    /// With nothing to do: look whether somebody else has written the page or its comments. Says if so.
    pub fn idle(&mut self) -> bool {
        // While a comment is typed the page goes on, once there is a word of it.
        if self.left.is_some() || self.ask.is_some() && self.comments.drafted().is_none() {
            return false;
        }
        let mut news = self.ask.is_none() && self.comments.refresh();
        news |= self.sent.as_mut().is_some_and(Comments::refresh);
        let quiet = self.ed.mode() == "n" && self.ed.unfinished_command().is_empty() && self.ed.command_line().is_none() && self.ed.recording().is_none();
        if quiet && self.disk.changed() {
            if self.ed.text() == self.saved {
                match self.disk.read() {
                    Ok(text) => {
                        self.follow_page(&text);
                        self.saved = text;
                        self.says = "somebody else has written this page: this is how it is now".into();
                    }
                    Err(e) => self.says = e,
                }
                news = true;
            } else if self.says.is_empty() {
                self.says = OTHERS.into();
                news = true;
            }
        }
        news
    }

    /// To the page that a link was followed from.
    pub fn return_back(&mut self) {
        let Some(b) = self.back.pop() else { return };
        if b.file != self.disk.path && !self.load(&b.file) {
            self.back.push(b);
            return;
        }
        let most = self.ed.lines().iter().map(|l| l.len() + 1).sum::<usize>() - 1;
        self.go(b.at.min(most));
        self.show();
        self.top = b.top;
    }

    pub fn outside(&mut self, what: &str) {
        let with = std::env::var("PH_VIEW_OPEN").unwrap_or("open".into());
        let ok = std::process::Command::new(&with).arg(what).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
        self.says = match ok {
            Ok(_) => format!("opened {what}"),
            Err(e) => format!("cannot run {with}: {e}"),
        };
    }

    /// To the next link on the page, or the one before.
    pub fn step_link(&mut self, on: bool) {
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
    pub fn seen(&self) -> bool {
        let (line, byte) = self.ed.cursor();
        let from = self.offset(line, 0);
        self.page.near(from + byte, from, from + self.ed.lines()[line - 1].len()).is_none_or(|n| n == from + byte)
    }

    /// Where the marks are hidden also under the cursor, it does not stay on one: the same key goes on
    /// until it is on something that is seen, and after any other key the next letter has it.
    pub fn settle(&mut self) {
        let along = self.along.take();
        if self.way() != Marks::Typing || self.insert() || self.ed.command_line().is_some() || !self.ed.unfinished_command().is_empty() || self.ed.recording().is_some() {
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
    pub fn found(&self) -> Vec<Rect> {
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
    pub fn picked(&self) -> Vec<Rect> {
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
    pub fn go(&mut self, to: usize) {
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
    pub fn by_rows(&mut self, n: i64) {
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let x = if self.ed.wanted_column() == END { f64::MAX } else { self.want.unwrap_or(r.x) };
        let to = (row as i64 + n).clamp(0, self.page.row_count() as i64 - 1) as usize;
        if to != row && let Some(at) = self.page.at_row(to, x, self.insert()) {
            self.go(at);
        }
        self.want = Some(x);
    }

    /// The view goes up or down, and the cursor stays where it is as long as that is seen.
    pub fn scroll(&mut self, by: i64) {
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
    pub fn paste(&mut self, text: &str) {
        if let Some(a) = &mut self.ask {
            a.field.insert(text);
            return self.answer("");
        }
        if self.locked {
            self.says = LOCKED.into();
            return;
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
    pub fn screen(&mut self, k: &str, waits: &str) -> bool {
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

    // ---- a page that is locked ----

    /// Back to reading, in the same place. What is not written yet stays, and one reads it as it is now.
    pub fn lock(&mut self) {
        (self.locked, self.word) = (true, false);
        if self.ed.text() != self.saved {
            self.says = "not written yet: :w writes".into();
        }
    }

    /// Up or down by paragraphs, titles, items and lines of code. In one that is longer than the view it goes on first.
    fn step_line(&mut self, n: i64) {
        let text = self.ed.lines().join("\n");
        for _ in 0..n.abs().min(10_000) {
            let (from, to) = self.stop();
            let high = self.size.cell.1 as f64;
            if let Some(r) = self.page.band(from, to).filter(|_| n.abs() == 1) {
                let (above, below) = ((r.y / high) as i64 - self.top, ((r.y + r.h) / high) as i64 - self.top - self.shown());
                if n > 0 && below >= 0 || n < 0 && above < 0 {
                    return self.scroll(n * (self.shown() / 2));
                }
            }
            let Some(at) = self.beside(&text, if n > 0 { to + 1 } else { from.wrapping_sub(1) }, n > 0) else { return };
            self.go(at);
        }
    }

    /// The first place from here on that has words, down or up the page.
    fn beside(&self, text: &str, mut at: usize, down: bool) -> Option<usize> {
        while at <= text.len() {
            let (from, to) = self.page.stop(text, at);
            if let Some(first) = self.page.near(from, from, to.max(from + 1)).or_else(|| self.page.drawn(from).then_some(from)) {
                return Some(first);
            }
            at = if down { to + 1 } else { from.wrapping_sub(1) };
        }
        None
    }

    /// Where the page is locked the cursor is never on an empty line.
    fn land(&mut self, text: &str) {
        let waits = !self.ed.unfinished_command().is_empty() || self.ed.command_line().is_some();
        if !self.locked || self.word || waits || self.ed.selection().is_some() || self.page.row_count() == 0 {
            return;
        }
        let (from, to) = self.stop();
        if self.page.near(from, from, to.max(from + 1)).is_none() && !self.page.drawn(from)
            && let Some(at) = self.beside(text, to + 1, true).or_else(|| self.beside(text, from.wrapping_sub(1), false))
        {
            self.go(at);
        }
    }

    /// A key on a page that is locked. Says whether it is done with. What only moves, searches, selects or
    /// copies goes on to the engine, and all else is refused.
    fn read(&mut self, k: &str) -> bool {
        if self.eats > 0 && k != "\x1b" {
            self.eats = match k {
                _ if self.eats == 1 => 0,
                "i" | "a" | "f" | "F" | "t" | "T" | "g" | "'" | "`" | "[" | "]" => 1,
                k if k.chars().all(|c| c.is_ascii_digit()) => 2,
                _ => 0,
            };
            self.says = LOCKED.into();
            return true;
        }
        self.eats = 0;
        if let Some(c) = self.ed.command_line() {
            let what = c.trim_start_matches(':').trim();
            let fine = what.chars().all(|c| c.is_ascii_digit() || c == '$') || matches!(what, "q" | "q!" | "e" | "e!" | "noh" | "nohlsearch") || !self.fixed && matches!(what, "w" | "w!" | "wq" | "x");
            if k == "\r" && c.starts_with(':') && !fine {
                self.ed.key(Key::Esc);
                self.says = LOCKED.into();
                return true;
            }
            return false;
        }
        let waits = self.ed.unfinished_command();
        // Behind a count and the name of a register a command begins.
        let mut named = waits.trim_start_matches(|c: char| c.is_ascii_digit());
        while let Some(r) = named.strip_prefix('"').filter(|r| !r.is_empty()) {
            named = r[r.chars().next().map_or(0, char::len_utf8)..].trim_start_matches(|c: char| c.is_ascii_digit());
        }
        let begins = named.is_empty();
        if !begins {
            let fine = match named.chars().last() {
                Some('g') => matches!(k, "g" | "e" | "E" | "j" | "k" | "_" | "v" | "\x1b"),
                Some(']' | '[') => matches!(k, "c" | "(" | ")" | "{" | "}" | "[" | "]" | "'" | "`" | "\x1b"),
                Some('z') => matches!(k, "t" | "z" | "b" | "." | "-" | "\r" | "\x1b"),
                _ => true,
            };
            if !fine {
                self.eats = if matches!(k, "u" | "U" | "~" | "q" | "w" | "?" | "@") && named.ends_with('g') && self.ed.selection().is_none() { 2 } else { 0 };
                self.ed.key(Key::Esc);
                self.says = LOCKED.into();
            } else if matches!(named.chars().last(), Some(']' | '[' | 'g')) {
                self.word = matches!(k, "e" | "E" | "_" | "v");
            }
            return !fine;
        }
        let visual = self.ed.selection().is_some();
        let count = waits.parse::<i64>().unwrap_or(1);
        let at = self.cursor();
        let unsaved = self.ed.text() != self.saved;
        let mut end = || {
            if !waits.is_empty() {
                self.ed.key(Key::Char('g'));
                self.ed.key(Key::Esc);
            }
        };
        match k {
            "\r" if visual => self.ask(),
            _ if !visual && waits.is_empty() && !(k == "n" && self.lit) && self.with.ends.iter().any(|e| e.0 == k) => {
                if unsaved {
                    self.says = "not written yet: :w writes".into();
                    return true;
                }
                self.ended = Some(format!("{k} {}", self.ed.cursor().0));
                self.quit = true;
            }
            "\t" if !visual && self.with.other.is_some() => {
                end();
                self.lends = self.with.other.clone();
            }
            "j" | "k" if !visual => {
                end();
                self.word = false;
                self.chosen = None;
                self.step_line(if k == "j" { count } else { -count });
            }
            // From link to link, as in ph view.
            "\x1b[B" | "\x1b[A" if !visual => {
                end();
                self.word = true;
                self.step_link(k == "\x1b[B");
            }
            // On a link it opens that, and else it comments. The same when one edits.
            "\r" if !visual => {
                end();
                match self.link(self.cursor()).filter(|_| self.word) {
                    Some(l) => self.follow(&l),
                    None => self.ask(),
                }
            }
            "\x1b[C" | "\x1b[D" if !visual && self.page.slide(at, if k == "\x1b[C" { 0.3 } else { -0.3 }) => end(),
            "q" if !visual && unsaved => {
                end();
                self.says = "not written yet: :w writes, :q! closes without".into();
            }
            "q" if !visual => self.quit = true,
            "\x7f" if !visual => {
                end();
                self.return_back();
            }
            "i" if !visual && self.fixed => {
                end();
                self.says = "this page is only to read".into();
            }
            "i" if !visual => {
                self.locked = false;
                return false;
            }
            "i" | "a" | "o" if visual => return false,
            _ => {
                let along = matches!(k, "h" | "l" | "w" | "b" | "e" | "W" | "B" | "E" | "0" | "^" | "$" | "f" | "F" | "t" | "T" | ";" | "," | "%" | "/" | "?" | "n" | "N" | "*" | "#" | "v" | "V" | "\x16" | "\x1b[C" | "\x1b[D" | "`");
                let lines = matches!(k, "j" | "k" | "g" | "G" | "{" | "}" | "(" | ")" | "H" | "L" | "M" | "'" | "\x04" | "\x15" | "\x06" | "\x02" | "\x05" | "\x19" | "\x0f" | "\x1b[i" | "\x1b[A" | "\x1b[B" | "\x1b[H" | "\x1b[F" | "\x1b[5~" | "\x1b[6~" | "\x1b");
                let stays = matches!(k, "z" | "]" | "[" | "m" | "y" | "Y" | "\"" | ":" | "\x0c") || k.chars().all(|c| c.is_ascii_digit());
                if !along && !lines && !stays {
                    end();
                    self.eats = match k {
                        "r" | "@" => 1,
                        "c" | "d" | "<" | ">" | "=" | "!" if !visual => 2,
                        _ => 0,
                    };
                    self.says = LOCKED.into();
                    return true;
                }
                // A 0 behind a count belongs to it.
                self.word = if stays || k == "0" && !waits.is_empty() { self.word } else { along || visual && k != "\x1b" };
                return false;
            }
        }
        true
    }

    pub fn key(&mut self, k: &str) {
        self.says.clear();
        if let Some(left) = &self.left {
            match k {
                "y" => {
                    let text = left.text.clone();
                    self.put(&text);
                    self.keep();
                    self.says = "here they are, and not saved yet: :w saves, :e! goes back to the file".into();
                }
                "n" => self.says = {
                    let (at, home) = (left.aside().display().to_string(), std::env::var("HOME").unwrap_or_default());
                    format!("kept in {}", at.strip_prefix(&home).map_or(at.clone(), |r| format!("~{r}")))
                },
                _ => return,
            }
            if let Some(l) = self.left.take().filter(|_| k == "y") {
                l.done();
            }
            return;
        }
        if self.ask.is_some() {
            return self.answer(k);
        }
        // Escape and a letter in one go are two keys, as in Vim.
        if let Some(rest) = k.strip_prefix('\x1b').filter(|r| r.chars().count() == 1) {
            self.key("\x1b");
            return self.key(rest);
        }
        if self.locked && self.read(k) {
            return;
        }
        if k == "\x1b" && self.layers && !self.locked && self.ed.mode() == "n" && self.ed.unfinished_command().is_empty() && self.ed.command_line().is_none() {
            return self.lock();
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
        if moves && k == "l" && matches!(&*waits, "]" | "[") {
            self.ed.key(Key::Esc);
            if mode == "n" {
                self.step_link(waits == "]");
            }
            return;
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
            // The clipboard may have changed since: "+ and CTRL-R +, and . and @ once it was used.
            let named = matches!(k, Key::Char('+' | '*')) && (self.ed.unfinished_command().ends_with('"') || self.last == Some(Key::Ctrl('r')));
            if named || (self.clip.is_some() && matches!(k, Key::Char('.' | '@')) && !self.insert()) {
                // If it is what it was before, our own words are newer.
                let now = clipboard();
                if self.clip.as_ref().is_none_or(|c| c.1 != now) {
                    self.ed.set_register('+', &now);
                    self.clip = Some((now.clone(), now));
                }
            }
            self.last = Some(k);
            let had = self.locked.then(|| self.ed.register('"'));
            if k == Key::Enter && let Some(c) = self.ed.command_line().filter(|c| c.starts_with(['/', '?']) && c.len() > 1) {
                self.sought = c;
            }
            self.ed.key(k);
            // While one reads there is no other place to put it.
            if had.is_some_and(|h| h != self.ed.register('"')) {
                self.copied(&self.ed.register('"'));
            }
            if let Some(clip) = &mut self.clip
                && let now = self.ed.register('+')
                && now != clip.0
            {
                self.copies = Some(now.clone());
                clip.0 = now;
            }
            self.host();
            let goes = matches!(k, Key::Left | Key::Right | Key::Backspace | Key::Char('h' | 'l' | 'w' | 'b' | 'e' | 'W' | 'B' | 'E' | ' '));
            self.along = (goes && moves && waits.chars().all(|c| c.is_ascii_digit())).then_some(k);
        }
    }

    fn copied(&mut self, words: &str) {
        self.copies = Some(words.into());
        self.says = "copied".into();
    }

    /// Lines after a colon that the engine leaves to us.
    pub fn host(&mut self) {
        while let Some(line) = self.ed.host_line().map(str::to_string) {
            let (name, force) = line.trim().strip_suffix('!').map_or((line.trim(), false), |n| (n, true));
            let mut ok = true;
            if matches!(name, "w" | "wq" | "x") && !force && self.disk.changed() {
                (self.says, ok) = (OTHERS.into(), false);
            } else if matches!(name, "w" | "wq" | "x") {
                let text = self.ed.text();
                match self.disk.save(&text) {
                    Ok(()) => {
                        self.says = "written".into();
                        self.saved = text;
                        // Its lines may have other numbers by now.
                        if let Err(e) = self.comments.write() {
                            self.says = e;
                        }
                    }
                    Err(e) => (self.says, ok) = (e, false),
                }
            }
            match name {
                "q" if !force && self.ed.text() != self.saved => (self.says, ok) = ("not written yet: :w writes, :q! leaves without".into(), false),
                "q" | "wq" | "x" => self.quit = ok,
                "w" => {}
                "e" if !force && self.ed.text() != self.saved => (self.says, ok) = ("not written yet: :e! takes the file and drops what you changed".into(), false),
                "e" => match self.disk.read() {
                    Ok(text) => {
                        self.put(&text);
                        self.saved = text;
                        return;
                    }
                    Err(e) => (self.says, ok) = (e, false),
                },
                "noh" | "nohlsearch" => self.lit = false,
                _ => (self.says, ok) = (format!("no such command here: {line}"), false),
            }
            self.ed.host_done(ok);
        }
    }

    pub fn mouse(&mut self, b: u32, x: f64, y: f64, press: bool) {
        if b == 0 && press {
            self.says.clear();
        }
        match b {
            64 => self.scroll(-3),
            65 => self.scroll(3),
            // Two fingers sideways, over something that is wider than the page.
            66 | 67 => {
                let row = self.page.row_at(y + (self.top * self.size.cell.1 as i64) as f64);
                if let Some(at) = self.page.at_row(row, 0.0, false) {
                    self.page.slide(at, if b == 67 { 0.04 } else { -0.04 });
                }
            }
            0 if press && self.ask.is_some() => {
                let (down, number) = (y + (self.top * self.size.cell.1 as i64) as f64, self.on().unwrap_or(0));
                if self.page.box_of(|i, r| i == number && down >= r.y && down < r.y + r.h).is_some()
                    && let Some(at) = self.page.in_said(number, None, (x, down))
                    && let Some(a) = &mut self.ask
                {
                    a.field.put(at);
                }
            }
            _ if self.ask.is_some() => {}
            0 if press && self.ed.command_line().is_none() && self.ed.unfinished_command().is_empty() => {
                let down = y + (self.top * self.size.cell.1 as i64) as f64;
                let row = self.page.row_at(down);
                // A click on a comment changes it.
                if !self.insert() && let Some((i, _)) = self.page.box_of(|i, r| i < self.comments.all.len() && x >= r.x && x < r.x + r.w && down >= r.y && down < r.y + r.h) {
                    self.chosen = Some(i);
                    self.go(self.comments.all[i].from);
                    return self.ask();
                }
                if self.ed.mode() == "n" && let Some(at) = self.page.box_at(row, x) {
                    if self.locked {
                        self.says = LOCKED.into();
                        return;
                    }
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
                    (self.want, self.word) = (None, false);
                    self.press = Some((at, x, y, link));
                    // Two clicks take the word, three the line.
                    if self.locked && again {
                        self.press = None;
                        self.ask();
                    } else if self.ed.mode() == "n" && again {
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
                } else if let Some((from, to)) = self.selected().filter(|_| self.locked) {
                    // As in ph view: what was dragged over is copied, as one reads it.
                    let words: Vec<String> = self.comments.words(from, to).lines().map(|l| l.trim_end().into()).collect();
                    self.copied(&words.join("\n"));
                }
            }
            // With the button down over the page: visual mode, from where it went down.
            32 => {
                let Some((from, a, b, _)) = self.press else { return };
                if self.ed.selection().is_none() {
                    // A hand is never quite still, and a cell is one letter.
                    if (x - a).hypot(y - b) < self.size.cell.0 as f64 * 0.75 {
                        return;
                    }
                    if self.insert() {
                        self.ed.key(Key::Esc);
                    }
                    self.go(from);
                    self.word = true;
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

    /// The row under the page, and the cursor in it.
    pub fn status(&self) -> (String, Option<usize>) {
        if let Some(l) = &self.left {
            let lines = l.text.lines().count();
            let ask = format!("Words that were never saved, from {} ({lines} lines).  y takes them  n leaves them", l.ago);
            return (format!("\x1b[38;2;255;94;135m {}", fit(&ask, self.size.cols.saturating_sub(2))), None);
        }
        if let Some(c) = self.ed.command_line() {
            let n = c.chars().count();
            return (format!("\x1b[38;2;220;217;230m{c}"), Some(n));
        }
        let name = match self.ed.mode().chars().next() {
            Some('n') if self.locked => "READING",
            Some('i') => "INSERT",
            Some('R') => "REPLACE",
            Some('v') => "VISUAL",
            Some('V') => "V-LINE",
            Some('\u{16}') => "V-BLOCK",
            _ => "NORMAL",
        };
        let file = self.disk.path.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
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
            let link = self.link(self.cursor()).filter(|_| self.ed.mode() == "n" && (!self.locked || self.word));
            let (on, all_of) = (self.comment(), self.comments.all.len());
            let few = match all_of {
                _ if self.ask.as_ref().is_some_and(|a| a.was.is_some()) => "Enter keeps it   alt+Enter new line   Ctrl-U Enter removes it   ".into(),
                _ if self.ask.is_some() => "Enter keeps it   alt+Enter new line   ".into(),
                _ if self.ed.selection().is_some() => "Enter comments   ".into(),
                _ if self.locked && self.page.wide(self.cursor()) => "← → move it   ".into(),
                _ if link.is_some() => format!("Enter opens {}   ", link.unwrap_or_default().chars().take(self.size.cols / 3).collect::<String>()),
                _ if on.is_some() => format!("{}   comment {} of {all_of}   ", "Enter changes", on.unwrap_or(0) + 1),
                _ if !self.back.is_empty() => "Backspace goes back   ".into(),
                0 => String::new(),
                1 => "]c 1 comment   ".into(),
                n => format!("]c {n} comments   "),
            };
            if self.ask.is_some() {
                few
            } else if self.locked {
                let comments = if few.starts_with("Enter") { "" } else { "Enter comments   " };
                let ends: String = self.with.ends.iter().map(|(k, w)| format!("{k} {w}   ")).collect();
                let other = if self.with.other.is_some() { "Tab switches   " } else { "" };
                format!("{few}{comments}{ends}{other}{}q closes   {n}/{all}", if self.fixed { "" } else { "i edits   " })
            } else {
                format!("{few}Tab  marks: {}   {n}/{all}", self.marks.name())
            }
        };
        let lead = page::lead()[0];
        let line = format!(" {name}  {file}{plus}  {}", self.ed.unfinished_command());
        let room = self.size.cols.saturating_sub(line.chars().count() + 1);
        // In a narrow pane the last hints stay: how to close, and where one is.
        let mut says = says.as_str();
        while says.chars().count() > room && let Some((_, rest)) = says.split_once("   ") {
            says = rest;
        }
        let says: String = says.chars().take(room).collect();
        (format!("\x1b[1;38;2;{};{};{}m {name}\x1b[0;38;2;143;138;163m{}{:>room$}", lead.0, lead.1, lead.2, &line[1 + name.len()..], says), None)
    }
}
