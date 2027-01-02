// One page that is open: the engine holds its text and does the keys, page.rs lays it out, and here is
// what is between the two: the cursor on the page, the view, comments, links, and the row at the bottom.
use crate::code::{foreign, language};
use crate::comments::{Comment, Comments, WHOLE};
use crate::disk::{Disk, Guard, Left};
use crate::field::{Did, Field, fit};
use crate::page::{self, Eye, Link, Over, Page, Rect, Said};
use crate::term::Size;
use rustvim_engine::{Editor, Key};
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
    /// What the last row says of that, in place of "Tab switches".
    pub switches: Option<String>,
    /// The key by which the program itself closes the page, and a word for it, in place of "q closes". Then q does nothing.
    pub closes: Option<(String, String)>,
    /// What `r` on a block for a shell runs while one reads, with the block on its input. It says in one line what became of it.
    pub run: Option<String>,
    /// A scheme, and what a link of it runs, with the address on its input. It says in one line what became of it.
    pub links: Option<(String, String)>,
    /// What changes the page, for one that is only to read: a command, as it is said to the person.
    pub edit: Option<String>,
}

pub struct App {
    pub ed: Editor,
    pub disk: Disk,
    /// The text as it is on the disk.
    pub saved: String,
    /// One reads: j and k go from paragraph to paragraph. Any key that goes along a line or changes something leads on to normal mode.
    pub locked: bool,
    /// Reading, j and k by the rows one sees, and what else is ours. Not where the tests ask for Vim alone.
    pub layers: bool,
    /// No key changes the page.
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
    /// The key before went to a link, and Enter opens that. Everywhere else Enter comments.
    pub at_link: bool,
    /// Pictures from elsewhere that somebody wants to see.
    pub allowed: Vec<String>,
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
    /// How many rows from the top the cursor is to be, once the page is laid out.
    aims: Option<i64>,
    /// The page was opened, and no key has gone into its front matter yet.
    shut: bool,
    /// The key that came last, if it is one that goes along a line and nothing waits for more, and where the cursor was before.
    pub along: Option<(Key, usize)>,
    /// Where j and k aim for, in pixels.
    pub want: Option<f64>,
    /// The view was moved while the cursor was here, and need not show all of a picture.
    calm: Option<usize>,
    /// Since when the file is empty, and was not before.
    emptied: Option<Instant>,
    /// Since when it stands there that somebody else has written the page.
    told: Option<Instant>,
    pub says: String,
    pub quit: bool,
    /// Whether what was searched for is lit.
    pub lit: bool,
    pub comments: Comments,
    /// The comment whose row one is on. The cursor of the engine is then in the line over it.
    pub chosen: Option<usize>,
    /// d was pressed on it, and once more deletes it.
    pub doomed: bool,
    /// The line that the last key found the cursor in.
    came: usize,
    /// The comment that is being typed.
    pub ask: Option<Ask>,
    /// The row under the page, which says where we are, and the cursor in it.
    pub foot: (String, Option<usize>),
    /// Where the mouse went down: the place in the file, on the screen, and the link there.
    pub back: Vec<Back>,
    /// The same the other way, for who has gone back.
    pub ahead: Vec<Back>,
    /// A Z was typed, and a second one closes.
    zed: bool,
    /// Pages with words that are not written yet, as they were when a link led away from them.
    pub aside: Vec<App>,
    pub press: Option<(usize, f64, f64, Option<Link>)>,
    /// The file for the comments of every page, if one was named.
    pub notes: Option<PathBuf>,
    pub clicked: (Option<Instant>, f64, f64, u32),
    /// The swipe of 2 fingers: its last report, how far it went sideways and up or down of late, and whether it is one sideways.
    swipe: (Option<Instant>, f64, f64, bool),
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
    /// Escape was pressed, and once more deletes it.
    pub sure: bool,
}

/// Whether a name is an ID and no word that somebody chose.
fn hex(name: &str) -> bool {
    name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

/// What the clipboard of the Mac holds.
fn clipboard() -> String {
    let out = std::process::Command::new("pbpaste").env("LC_ALL", "en_US.UTF-8").stderr(std::process::Stdio::null()).output();
    out.map_or(String::new(), |o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Before the words of a comment that is still being typed.
const UNFINISHED: &str = "(unfinished) ";
/// Below a change that is not finished: the words that it would take the place of, so that they are in the file all the time.
const BEFORE: &str = "\n(in place of) ";

/// What is typed of a comment in the file, and its words as they were finished last, if they were.
fn parts(says: &str) -> (&str, Option<&str>) {
    let Some(typed) = says.strip_prefix(UNFINISHED) else { return (says, Some(says)) };
    typed.split_once(BEFORE).map_or((typed, None), |(typed, old)| (typed, Some(old)))
}
const FIXED: &str = "this page is only to read";
/// The view goes along when what one is at comes to this part of it from the top or the bottom: 3 is a third. While one
/// types it does so only at its very edge.
const VIEW_EDGE: i64 = 3;
const UNSAVED: &str = "not written yet: :w writes, :q! closes without";
const OTHERS: &str = "somebody else has written this file: :w! writes over it, :e! takes theirs";

/// Whether a person sees a character as what it is. A blank of another kind, one with no width and one that turns the
/// direction do not look like what a shell gets.
fn seen(c: char) -> bool {
    let hidden = matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}');
    matches!(c, ' ' | '\n' | '\t') || !c.is_whitespace() && !c.is_control() && !hidden
}

/// What closes the page, after a colon.
fn closes(what: &str) -> bool {
    matches!(what.strip_suffix('!').unwrap_or(what), "q" | "quit" | "qa" | "qall" | "wq" | "wqa" | "wqall" | "x" | "xa" | "xall" | "exit")
}

/// Vim's engine as Markdown wants it: a step of 4 columns, in blanks and never a tab.
fn editor(text: &str) -> Editor {
    let mut ed = Editor::new(text);
    ed.set_indent_step(4, true);
    ed
}

impl App {
    pub fn new(disk: Disk, text: String, size: Size, notes: Option<PathBuf>) -> App {
        let comments = Comments::new(&disk.path, notes.clone(), editor(&text).lines().join("\n").as_str());
        let mut a = App { ed: editor(&text), disk, saved: text, locked: false, layers: true, fixed: false, at_link: false, allowed: vec![], eats: 0, guard: None, clip: None, copies: None, last: None, left: None, page: Page::new(1, 1.0), size, how: (false, false), with: With::default(), sent: None, ended: None, lends: None, sought: String::new(), top: 0, aims: None, emptied: None, shut: false, along: None, want: None, calm: None, told: None, says: String::new(), quit: false, lit: false, comments, chosen: None, doomed: false, came: 1, ask: None, foot: (String::new(), None), back: vec![], ahead: vec![], zed: false, aside: vec![], notes, press: None, clicked: (None, 0.0, 0.0, 0), swipe: (None, 0.0, 0.0, false) };
        // Code, diffs and a GIF are only to read.
        let code = language(&a.disk.path).is_some() || a.disk.film();
        (a.locked, a.fixed) = (code, code);
        a.fit(size);
        a.shut = true;
        a.pass_front(false);
        a
    }

    /// How one asked for it: to read, and whether i goes on to editing.
    pub fn open_to(&mut self, read: bool, fixed: bool) {
        self.how = (read, fixed);
        if self.page.code.is_none() && !self.disk.film() {
            (self.locked, self.fixed) = (read, fixed);
        }
    }

    pub fn with(&mut self, with: With) {
        self.sent = with.sent.clone().map(|f| Comments::new(&self.disk.path, Some(f), &self.text()));
        self.with = with;
    }

    pub fn resize(&mut self, size: Size) {
        self.fit(size);
        self.show();
    }

    fn fit(&mut self, size: Size) {
        self.size = size;
        self.page = Page::new(size.cols * size.cell.0, size.unit());
        self.page.code = language(&self.disk.path).filter(|_| !self.disk.film());
        self.page.allowed = self.allowed.clone();
        self.page.dir = self.real().parent().unwrap_or("/".as_ref()).into();
    }

    /// Begin at a line, in the middle of the view.
    pub fn start(&mut self, line: usize) {
        if line > 1 {
            self.to_line(line);
            self.pass_front(false);
        }
    }

    /// To a line, in the middle of the view. Not away from a comment that is being typed.
    pub fn to_line(&mut self, line: usize) {
        if self.ask.is_none() {
            self.end_selection();
            (self.chosen, self.at_link) = (None, false);
            self.go(self.offset(line.clamp(1, self.ed.lines().len()), 0));
            self.aims = Some(self.shown() / 3);
        }
    }

    /// Whether a key would be a command of the program that opened the page: one reads, and nothing waits for more keys.
    /// An n is the next match while a search is lit.
    pub fn free(&self, k: &str) -> bool {
        let quiet = self.ask.is_none() && self.left.is_none() && !self.doomed && self.eats == 0;
        self.locked && quiet && self.quiet() && !(k == "n" && self.lit)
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

    fn lay(&mut self, text: &str) {
        // Two screens more than one sees, so that no step goes beyond it. Once all is there it stays so.
        let screen = self.shown() as f64 * self.size.cell.1 as f64;
        let all = self.page.whole && self.page.need.0 == f64::MAX;
        self.page.need = if all { (f64::MAX, 0.0) } else { (self.top as f64 * self.size.cell.1 as f64 + 3.0 * screen, 2.0 * screen) };
        let eye = Eye { cursor: self.cursor(), insert: self.insert(), reads: self.locked, shut: self.shut(text) };
        self.page.show(text, eye, &self.said(text));
        if self.page.whole {
            self.page.need.0 = f64::MAX;
        }
    }

    /// The rest of a long page, all of it or for so many milliseconds. Says whether something is left.
    pub fn rest(&mut self, ms: Option<u64>) -> bool {
        if !self.page.whole && self.page.row_count() > 0 {
            let far = Duration::from_secs(1000);
            self.page.time = Some(Instant::now() + ms.map_or(far, Duration::from_millis));
            let text = self.text();
            self.lay(&text);
            self.page.time = None;
        }
        !self.page.whole
    }

    /// Whether the front matter stays a table also with the cursor in it: while one only reads, and on a page that has nothing
    /// else, until a key goes into it.
    fn shut(&self, text: &str) -> bool {
        self.locked || self.fixed || self.shut && page::front(text) == Some(text.len())
    }

    /// A line below the front matter, to type in.
    fn below_front(&mut self) {
        self.go(self.offset(self.ed.lines().len(), 0));
        self.ed.key(Key::Char('o'));
    }

    /// The page as it is laid out: its lines, since the text of the engine cannot say whether an empty line at its end is one.
    pub fn text(&self) -> String {
        self.ed.lines().join("\n")
    }

    /// A command or a line behind : or / is half typed.
    fn waits(&self) -> bool {
        self.ed.command_line().is_some() || !self.ed.unfinished_command().is_empty()
    }

    /// Normal mode, and nothing is going on.
    fn quiet(&self) -> bool {
        self.ed.mode() == "n" && !self.waits() && self.ed.recording().is_none()
    }

    /// Whether the cursor is in front matter that is shown as a table, since the page has nothing else.
    fn in_front(&self) -> bool {
        let text = self.text();
        self.page.code.is_none() && page::front(&text) == Some(text.len()) && self.shut(&text) && self.ed.mode() == "n" && !self.waits()
    }

    /// From the front matter to the first words behind it, or to the line behind it if there are none. When one only reads
    /// that is so after each key, and else when a page is opened.
    fn pass_front(&mut self, reads: bool) {
        if self.page.code.is_some() || reads && !(self.locked || self.fixed) {
            return;
        }
        let text = self.text();
        if let Some(end) = page::front(&text).filter(|end| self.cursor() <= *end) {
            let words = text[end..].find(|c: char| !c.is_whitespace()).map(|n| end + n);
            self.go(words.map_or((end + 1).min(text.len()), |at| text[..at].rfind('\n').map_or(0, |n| n + 1)));
        }
    }

    /// Lay out what is there now, and bring the cursor into view.
    pub fn show(&mut self) {
        let text = self.text();
        self.comments.follow(&text);
        if let Some(s) = &mut self.sent {
            s.follow(&text);
        }
        // What is being typed goes with its place too.
        if let (Some(a), Some((from, to))) = (&mut self.ask, self.comments.drafted()) {
            (a.about.from, a.about.to) = (from, to);
        }
        // Who has moved the view keeps it so, also if the cursor goes on from an empty line.
        let calm = self.calm == Some(self.cursor());
        self.pass_front(true);
        // Where the cursor may be only the page knows, so what is new is laid out first: all of it, what follows below, or
        // another text, since somebody else may have written it and the places of the old one lead nowhere.
        let new = self.page.row_count() == 0 || !self.page.has(&text, self.cursor());
        if new {
            self.lay(&text);
        }
        let was = self.cursor();
        self.land(&text);
        // While one reads only the comments look different by where the cursor is.
        if !new || self.cursor() != was && !(self.comments.all.is_empty() && self.sent.is_none()) {
            self.lay(&text);
        }
        self.off_dashes();
        self.settle();
        self.calm = calm.then(|| self.cursor());
        self.foot = self.status();
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let high = self.size.cell.1 as f64;
        if let Some(below) = self.aims.take() {
            self.top = ((r.y / high) as i64 - below).max(0);
        }
        // The comment on it is to be seen too.
        let on = self.on();
        let low = self.page.box_of(|i, _| Some(i) == on).map_or(r.y + r.h, |b| b.1.y + b.1.h);
        // While one reads that is the whole paragraph, as the bar beside it says, and else the row of the cursor.
        let (from, to) = self.stop();
        let all = self.page.band(from, to).filter(|_| self.locked).unwrap_or(r);
        let (a, b) = ((all.y.min(r.y) / high) as i64, (low.max(all.y + all.h).max(r.y + r.h) / high) as i64);
        let room = self.shown();
        let last = (self.page.height / high).ceil() as i64 - room;
        // All of it with some rows around. If the view was moved, or if there is no room for all, a row of it.
        let (least, most) = if calm { (a + 1 - room, (self.page.span(row).1 / high) as i64 - 1) } else { (b + 1 + self.edge() - room, a - self.edge()) };
        // With the first row of words comes the table of the front matter over it. Where both have no room one reads from the
        // top of the table and the view goes down over it, while the cursor is on the first letter. Else the words are seen.
        let first = page::front(&text).is_some_and(|end| match text.get(end..self.cursor()) {
            // A view that was moved goes on over the table once nothing with words stands before the cursor, as behind a comment of HTML.
            Some(_) if calm => self.beside(&text, from.wrapping_sub(1), false).is_none(),
            Some(t) => t[..t.rfind('\n').unwrap_or(0)].trim().is_empty() && self.page.leads(row, self.cursor()).is_some_and(|start| start || b < room || !(self.locked || self.fixed)),
            None => false,
        });
        let (least, most) = match (first, calm) {
            (true, true) => (0, most),
            (true, false) if self.locked || self.fixed => (0, 0),
            (true, false) => ((b + 1 - room).max(0), (b + 1 - room).max(0)),
            _ => (least, most),
        };
        self.top = self.top.clamp(least.min(most), least.max(most)).min(last).max(0);
    }

    /// The last letter that a comment is about. Its row is under that.
    fn end(text: &str, c: &Comment) -> usize {
        c.from + text.get(c.from..c.to.min(text.len())).map_or(0, |t| t.trim_end().len().saturating_sub(1))
    }

    /// The comments as they stand on the page, in the order of the file, and behind them a new one that is being typed.
    fn said(&self, text: &str) -> Vec<Said> {
        let on = self.on();
        // In a diff it is the line of the file that has changed.
        let places = if matches!(self.page.code.as_deref(), Some("diff" | "patch")) { crate::comments::places(text) } else { vec![] };
        let line = |c: &Comment| {
            let whole = self.page.stop(text, c.from);
            let words: String = c.quote.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
            let part = c.from > whole.0 + 4 || c.to < whole.1 || c.to > whole.1;
            let at = text[..c.from.min(text.len())].matches('\n').count() + 1;
            let at = places.get(at - 1).map_or(at, |p| p.1);
            if c.quote == WHOLE { "on the whole page".into() } else if c.to <= c.from { "its words are gone from the page".into() } else if part { format!("line {at}, on '{words}'") } else { format!("line {at}") }
        };
        // One whose words are gone stands at the line where they were.
        let place = |c: &Comment| if c.to > c.from { App::end(text, c) } else { c.from.min(text.trim_end().len()) };
        let mut all: Vec<Said> = self.comments.all.iter().enumerate().map(|(i, c)| Said { at: place(c), text: c.says.clone(), under: line(c), on: Some(i) == on, caret: None, sent: false }).collect();
        if let Some(a) = &self.ask {
            let under = if a.sure && a.was.is_some() { "leave it as it was? Escape again drops what you changed, any other key goes on" } else if a.sure { "delete this comment? Escape again deletes it, any other key goes on" } else if a.about.quote == WHOLE { "you are typing a comment on the whole page: Enter finishes it" } else { "you are typing a comment: Enter finishes it" };
            let typed = Said { at: place(&a.about), text: a.field.text.clone(), under: under.into(), on: true, caret: Some(a.field.caret()), sent: false };
            match on.filter(|_| a.was.is_some()) {
                Some(i) => all[i] = typed,
                None => all.push(typed),
            }
        }
        // Behind ours, whose numbers they do not change.
        all.extend(self.sent.iter().flat_map(|s| &s.all).map(|c| Said { at: place(c), text: c.says.clone(), under: format!("sent before, {}", line(c)), on: false, caret: None, sent: true }));
        all
    }

    /// The number of the comment that is typed, or that the cursor is on.
    fn on(&self) -> Option<usize> {
        match &self.ask {
            Some(Ask { was: Some(w), .. }) => self.comments.all.iter().position(|c| c.is(w)),
            Some(_) => Some(self.comments.all.len()),
            None => self.comment(),
        }
    }

    pub fn over(&self) -> Over {
        let on = self.comment();
        // A comment on a whole line stands under it, and only one on some of its words has to say on which.
        let text = self.text();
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
        // On the row of a comment, or on the line as a whole, the mark at the left says it, and there is no cursor.
        let row = self.ask.is_none().then(|| self.comment()).flatten();
        let line = row.is_some() || self.ask.is_some() || self.locked && !self.at_link && self.ed.selection().is_none();
        let band = match row {
            Some(i) => self.page.beside(i),
            None => (line && self.ask.is_none()).then(|| self.stop()).and_then(|(from, to)| self.page.mark(from, to)),
        };
        let link = self.link(self.cursor()).filter(|_| self.at_link);
        let frames = link.map_or(vec![], |l| self.page.frames(l.from, l.to));
        let past = self.page.past(self.top as f64 * self.size.cell.1 as f64);
        Over { band, frames, past, picked: self.picked(), found: self.found(), notes, cursor: cursor.filter(|_| !line && !self.at_link) }
    }

    // ---- comments ----

    /// The comment whose row one is on.
    pub fn comment(&self) -> Option<usize> {
        self.chosen.filter(|i| *i < self.comments.all.len())
    }

    /// The paragraph, title or item, or the line of code, that the cursor is in.
    fn stop(&self) -> (usize, usize) {
        self.page.stop(&self.text(), self.cursor())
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

    /// Enter: a new comment on what is selected, or on the paragraph. On the row of a comment that one is changed.
    pub fn ask(&mut self) {
        let picked = self.selected();
        let was = if picked.is_some() { None } else { self.comment().map(|i| self.comments.all[i].clone()) };
        let about = was.clone().unwrap_or_else(|| {
            let (from, to) = picked.unwrap_or_else(|| self.stop());
            let new = |from: usize, to: usize| Comment { from, to, says: String::new(), quote: self.comments.words(from, to) };
            // Only marks are selected: then it is about the paragraph, and what is typed next is not taken for commands.
            // There is always a line that has words, so that what is typed next is a comment.
            let all = self.stop();
            let text = self.text();
            let near = self.beside(&text, all.0, true).or_else(|| self.beside(&text, all.0.wrapping_sub(1), false));
            let all = near.map_or(all, |at| self.page.stop(&text, at));
            Some(new(from, to)).filter(|c| !c.quote.is_empty()).unwrap_or_else(|| new(all.0, all.1))
        });
        if about.quote.trim().is_empty() {
            self.says = "there are no words here to comment on".into();
            return;
        }
        // One that was cut off, as by a closed pane, goes on where it was.
        let says = parts(&about.says).0.to_string();
        self.ask = Some(Ask { field: Field::new(says, true), about, was, sure: false });
    }

    /// C: a new comment on the whole page, at its end.
    fn ask_on_all(&mut self) {
        let about = Comment::whole(&self.text());
        self.go(about.from);
        self.chosen = None;
        self.ask = Some(Ask { field: Field::new(String::new(), true), about, was: None, sure: false });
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
                let old = ask.was.as_ref().and_then(|w| parts(&w.says).1).map_or(String::new(), |old| format!("{BEFORE}{old}"));
                let says = format!("{UNFINISHED}{}{old}", ask.field.text.trim());
                ask.sure = false;
                if let Err(e) = self.comments.draft(Some(Comment { says, ..ask.about.clone() }).filter(|_| !ask.field.text.trim().is_empty()), ask.was.as_ref()) {
                    self.says = e;
                }
                self.ask = Some(ask);
                return;
            }
            Did::Leave => {
                let (now, was) = (ask.field.text.trim(), parts(&ask.about.says).0);
                // A change that was cut off before: the finished words are below it.
                let half = ask.was.as_ref().filter(|w| w.says.starts_with(UNFINISHED)).and_then(|w| Some(Comment { says: parts(&w.says).1?.into(), ..w.clone() }));
                if half.is_none() && (now.is_empty() || now == was.trim()) {
                    // Nothing was typed, so nothing is lost.
                    let _ = self.comments.draft(None, ask.was.as_ref());
                } else if !ask.sure {
                    self.ask = Some(Ask { sure: true, ..ask });
                    return;
                } else {
                    let _ = self.comments.draft(None, ask.was.as_ref());
                    if ask.was.is_some() {
                        self.says = "the comment is as it was".into();
                        if let Some(old) = half {
                            let _ = self.comments.keep(ask.was.as_ref(), old.clone());
                            self.chosen = self.comments.all.iter().position(|c| c.is(&old));
                        }
                    } else {
                        (self.chosen, self.says) = (None, "the comment is deleted".into());
                    }
                }
            }
            Did::Enter => {
                let (empty, fresh) = (ask.field.text.trim().is_empty(), ask.was.is_none());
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
                self.chosen = self.comments.all.iter().position(|c| c.from == new.from && c.says == new.says).filter(|_| !empty);
                // It is finished, and one goes on below it.
                if self.chosen.is_some() && fresh {
                    self.end_selection();
                    let says = std::mem::take(&mut self.says);
                    self.show();
                    // From the last row of what it is about, since it hangs under that one, and in the same column.
                    let x = self.want.or(self.page.find(self.cursor()).map(|f| f.1.x));
                    self.go(App::end(&self.text(), &new));
                    self.want = x;
                    if self.locked { self.step_line(1) } else { self.by_lines(1) }
                    self.says = says;
                }
            }
        }
        self.end_selection();
    }

    fn end_selection(&mut self) {
        if self.ed.selection().is_some() {
            self.ed.key(Key::Esc);
        }
    }

    /// The cursor goes into the line over the row of a comment.
    fn over_comment(&mut self, i: usize) {
        let text = self.text();
        self.go(App::end(&text, &self.comments.all[i]));
        self.chosen = Some(i);
    }

    /// Up or down to a place, or to the row of a comment that stands before it. Says whether there was one.
    fn step_to(&mut self, down: bool, to: Option<usize>) -> bool {
        let row = |at: usize| self.page.find(at).map(|f| f.1.y);
        let boxes = self.page.said_boxes();
        let here = self.comment().and_then(|i| boxes.iter().find(|b| b.0 == i)).map(|b| b.1.y).or(row(self.cursor())).unwrap_or(0.0);
        let there = to.map_or(if down { f64::MAX } else { f64::MIN }, |t| row(t).unwrap_or(here));
        let between = boxes.iter().filter(|(i, r)| *i < self.comments.all.len() && if down { r.y > here && r.y < there } else { r.y < here && r.y > there });
        let next = between.min_by(|a, b| (a.1.y - here).abs().total_cmp(&(b.1.y - here).abs())).map(|b| b.0);
        if let Some(t) = to.filter(|_| next.is_none() || !down) {
            self.go(t);
        }
        if next.is_some() || to.is_some() {
            self.chosen = next;
        }
        next.is_some() || to.is_some()
    }

    /// Up or down by the rows one sees, and those of comments are some of them.
    fn by_lines(&mut self, n: i64) {
        if !self.layers || self.insert() || self.ed.selection().is_some() || self.comments.all.is_empty() {
            return self.by_rows(n);
        }
        for _ in 0..n.abs().min(10_000) {
            let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
            let x = if self.ed.wanted_column() == END { f64::MAX } else { self.want.unwrap_or(r.x) };
            let next = if n > 0 { Some(row + 1).filter(|r| *r < self.page.row_count()) } else if self.comment().is_some() { Some(row) } else { row.checked_sub(1) };
            let to = next.and_then(|to| self.page.at_row(to, x, false));
            if !self.step_to(n > 0, to) {
                return;
            }
            self.want = Some(x);
        }
    }

    /// J and K: the lines from here on are selected, one more with each key. While one reads it goes by what one sees as one,
    /// a paragraph or a point of a list, and each is selected with all of its lines.
    fn extend(&mut self, down: bool) {
        self.chosen = None;
        let picked = self.ed.selection();
        if !self.locked {
            if picked.is_none() {
                self.ed.key(Key::Char('V'));
            }
            return self.ed.key(Key::Char(if down { 'j' } else { 'k' }));
        }
        let text = self.text();
        let here = self.stop();
        let began = picked.map_or(here, |s| self.page.stop(&text, self.offset(s.start.0, s.start.1)));
        let next = self.beside(&text, if down { here.1 + 1 } else { here.0.wrapping_sub(1) }, down).map_or(here, |at| self.page.stop(&text, at));
        self.pick_all(began, next);
    }

    /// Select from one paragraph to another, both with all of their lines. The cursor is at the far end of the other.
    fn pick_all(&mut self, began: (usize, usize), to: (usize, usize)) {
        self.end_selection();
        let (from, to) = if to.0 > began.0 { (began.0, to.1) } else { (began.1, to.0) };
        self.go(from);
        self.ed.key(Key::Char('V'));
        self.go(to);
    }

    /// To the next comment, or the one before.
    pub fn step(&mut self, on: bool) {
        let here = self.comment();
        self.chosen = self.comments.next(self.cursor(), here, on);
        match self.chosen {
            Some(i) => self.over_comment(i),
            None => self.says = "no comments here yet".into(),
        }
    }

    // ---- links ----

    /// Where the link leads that the cursor is on.
    pub fn link(&self, at: usize) -> Option<Link> {
        self.page.links.iter().rfind(|l| (l.from..l.to).contains(&at)).cloned()
    }

    /// The file itself: the trial works on copies under a folder that has their whole paths.
    fn real(&self) -> PathBuf {
        let from = std::path::absolute(&self.disk.path).unwrap_or(self.disk.path.clone());
        let trial = std::env::var_os("TRY").map(PathBuf::from);
        trial.and_then(|t| from.strip_prefix(t).ok().map(|p| PathBuf::from("/").join(p))).unwrap_or(from)
    }

    /// Enter on a link. One stays on it as long as it has led nowhere.
    fn enter_link(&mut self, link: &Link) {
        let was = (self.disk.path.clone(), self.cursor());
        self.follow(link);
        self.at_link = was == (self.disk.path.clone(), self.cursor());
    }

    /// Open what a link leads to: a page or code here, and outside only what a browser or a viewer shows. A page may come
    /// from a stranger, so nothing goes out that could run.
    pub fn follow(&mut self, link: &Link) {
        let leads = &*link.leads;
        let (path, name) = leads.split_once('#').unwrap_or((leads, ""));
        // Joplin's way to name another note.
        let note = path.strip_prefix(":/").filter(|id| hex(id)).map(|id| format!("{id}.md"));
        let path = note.as_deref().unwrap_or(path);
        let scheme = path.split_once(':').map(|s| s.0.to_lowercase()).filter(|s| !s.is_empty() && !s.contains(['/', '.']));
        if let Some(s) = scheme {
            if let Some((_, command)) = self.with.links.clone().filter(|(of, _)| *of == s) {
                return self.run(&command, leads);
            }
            if !matches!(&*s, "http" | "https" | "mailto") {
                self.says = format!("not opened, only http, https and mailto are: {leads}");
                return;
            }
            return self.outside(leads);
        }
        if self.page.elsewhere(leads) {
            // A picture that is not beside the page shows once somebody wants it.
            self.allowed.push(leads.into());
            self.page.allowed = self.allowed.clone();
            return;
        }
        let back = self.here();
        // Vim's own way back knows it too, as long as one stays on this page.
        "m'".chars().for_each(|c| self.ed.key(Key::Char(c)));
        if !path.is_empty() {
            // The trial copies what a link leads to.
            let trial = std::env::var_os("TRY").map(PathBuf::from);
            let to = self.real().parent().unwrap_or("/".as_ref()).join(path.replace("%20", " "));
            let Ok(to) = std::fs::canonicalize(&to) else {
                self.says = format!("there is no {path}");
                return;
            };
            if !to.is_file() {
                self.says = format!("not a file: {path}");
                return;
            }
            if foreign(&to) {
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
        let text = self.text();
        // In code #L12 is a line.
        let line = || name.strip_prefix('L')?.split('-').next()?.parse::<usize>().ok().map(|n| self.offset(n.clamp(1, self.ed.lines().len()), 0));
        let place = if self.page.code.is_some() { line() } else { page::title(&text, name) };
        match place.filter(|_| !name.is_empty()) {
            Some(at) => {
                self.go(at);
                self.aims = Some(1);
            }
            None if !name.is_empty() => self.says = format!("there is no title #{name}"),
            None => {}
        }
        self.back.push(back);
        self.ahead.clear();
    }

    fn here(&self) -> Back {
        Back { file: self.disk.path.clone(), at: self.cursor(), top: self.top }
    }

    /// Another file in place of this one, which must have been written.
    pub fn load(&mut self, file: &std::path::Path) -> bool {
        let real = |f: &std::path::Path| std::fs::canonicalize(f).unwrap_or(f.into());
        if real(file) == real(&self.disk.path) {
            return true;
        }
        let guard = if self.ed.text() == self.saved {
            self.guard.take()
        } else if self.guard.is_some() {
            // The words that are not written yet stay with this page, and with what keeps them.
            match Guard::new() {
                Ok(g) => Some(g),
                Err(e) => {
                    self.says = format!("not opened, the words here are not written yet: {e}");
                    return false;
                }
            }
        } else {
            None
        };
        let mut new = match self.aside.iter().position(|a| real(&a.disk.path) == real(file)) {
            Some(i) => self.aside.remove(i),
            None => match Disk::open(file.into()) {
                Ok((disk, text)) if file.exists() => {
                    let mut new = App::new(disk, text, self.size, self.notes.clone());
                    new.watch(guard);
                    new
                }
                gone => {
                    self.says = gone.err().unwrap_or(format!("{} is gone", file.display()));
                    if self.guard.is_none() {
                        self.guard = guard;
                    }
                    return false;
                }
            },
        };
        (new.how, new.layers) = (self.how, self.layers);
        if self.page.code.is_some() {
            new.open_to(self.how.0, self.how.1);
        } else if new.page.code.is_none() {
            (new.locked, new.fixed) = (self.locked, self.fixed);
        }
        let mut was = std::mem::replace(self, new);
        (self.back, self.ahead, self.aside) = (std::mem::take(&mut was.back), std::mem::take(&mut was.ahead), std::mem::take(&mut was.aside));
        self.fit(was.size);
        self.with(was.with.clone());
        if was.ed.text() != was.saved {
            was.keep();
            self.aside.push(was);
        }
        true
    }

    /// Whether there are words that are not written yet, here or on a page that a link led away from. Then it says so,
    /// and goes to that page.
    fn unsaved(&mut self) -> bool {
        if self.ed.text() == self.saved {
            let Some(file) = self.aside.last().map(|a| a.disk.path.clone()) else { return false };
            let here = self.here();
            if self.load(&file) {
                self.back.push(here);
            }
        }
        self.says = UNSAVED.into();
        true
    }

    // ---- words that are not saved ----

    /// Keep what is typed from here on, and ask about what was left behind.
    pub fn watch(&mut self, guard: Option<Guard>) {
        self.guard = guard;
        self.left = self.guard.as_ref().and_then(|g| g.left(&self.disk));
        if let Some(l) = self.left.take_if(|l| l.text == self.saved) {
            l.done();
        }
    }

    /// After every key, before it is on the screen: what one sees is kept.
    pub fn keep(&mut self) {
        let text = self.ed.text();
        if let Some(g) = &mut self.guard {
            g.keep(&self.disk, (text != self.saved && !self.quit).then_some(&text));
        }
        if self.quit {
            self.aside.iter_mut().for_each(|a| {
                a.quit = true;
                a.keep();
            });
        }
    }

    /// Another text in place of this one, with the cursor in the same line.
    fn put(&mut self, text: &str) {
        let (line, _) = self.ed.cursor();
        self.ed = editor(text);
        let line = line.min(self.ed.lines().len());
        self.go(self.offset(line, 0));
        self.want = None;
    }

    /// The page as somebody else has written it. The cursor stays on its words, those on their row of the screen, and
    /// what was searched for is still that.
    fn follow_page(&mut self, text: &str) {
        let (old, was) = (self.text(), self.cursor());
        let row = |a: &App, at: usize| a.page.find(at).map(|f| (f.1.y / a.size.cell.1 as f64) as i64);
        let below = row(self, was).unwrap_or(0) - self.top;
        self.ed = editor(text);
        if self.lit && !self.sought.is_empty() {
            self.sought.clone().chars().chain(['\r']).for_each(|c| self.ed.key(if c == '\r' { Key::Enter } else { Key::Char(c) }));
        }
        let new = self.text();
        let same = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
        let tail = old.bytes().rev().zip(new.bytes().rev()).take(old.len().min(new.len()) - same).take_while(|(a, b)| a == b).count();
        let mut at = if was <= same { was } else if was >= old.len() - tail { was + new.len() - old.len() } else { same }.min(new.len());
        while !new.is_char_boundary(at) {
            at -= 1;
        }
        self.go(at);
        self.want = None;
        self.aims = Some(below);
    }

    /// The comments as their file has them now, with the same one chosen. Says if somebody else has written there.
    fn hear(&mut self) -> bool {
        let on = self.comment().map(|i| self.comments.all[i].clone());
        let news = self.comments.refresh();
        if news {
            // They may stand in another order now.
            self.chosen = on.and_then(|on| self.comments.all.iter().position(|c| c.is(&on)));
        }
        news
    }

    /// How long until something on the screen that moves shows its next picture.
    pub fn moves(&self) -> Option<Duration> {
        let cell = self.size.cell.1 as f64;
        self.page.moves(self.top as f64 * cell, self.shown() as f64 * cell).map(Duration::from_secs_f64)
    }

    /// With nothing to do: look whether somebody else has written the page or its comments. Says if so.
    pub fn idle(&mut self) -> bool {
        self.rest(Some(20));
        // While a comment is typed the page goes on, once there is a word of it.
        if self.left.is_some() || self.ask.is_some() && self.comments.drafted().is_none() {
            return false;
        }
        let mut news = self.ask.is_none() && self.hear();
        news |= self.sent.as_mut().is_some_and(Comments::refresh);
        // Long enough to read it. Then the row says again where one is and what the keys do.
        if self.told.is_some_and(|t| t.elapsed() > Duration::from_secs(4)) {
            (self.told, news) = (None, true);
            self.says.clear();
        }
        // Who writes a page in place empties it first, so an empty one is believed only if it stays so. Else one would lose
        // the place one is at.
        let changed = self.quiet() && self.disk.changed();
        let empty = changed && !self.saved.is_empty() && self.disk.is_empty();
        self.emptied = self.emptied.filter(|_| empty).or(empty.then(Instant::now));
        if changed && self.emptied.is_none_or(|t| t.elapsed() > Duration::from_millis(400)) {
            if self.ed.text() == self.saved {
                match self.disk.read() {
                    Ok(text) => {
                        self.follow_page(&text);
                        self.saved = text;
                        self.says = "somebody else has written this page: this is how it is now".into();
                        self.told = Some(Instant::now());
                        news = true;
                    }
                    // It is so at each look, and is said once.
                    Err(e) => {
                        news |= self.says != e;
                        self.says = e;
                    }
                }
            } else if self.says.is_empty() {
                self.says = OTHERS.into();
                news = true;
            }
        }
        news
    }

    /// To the page that a link was followed from.
    /// To where a link led away from, or forward again.
    fn go_back(&mut self, back: bool) {
        let here = self.here();
        let Some(b) = (if back { &mut self.back } else { &mut self.ahead }).pop() else { return };
        if !self.load(&b.file) {
            if back { &mut self.back } else { &mut self.ahead }.push(b);
            return;
        }
        if back { &mut self.ahead } else { &mut self.back }.push(here);
        let most = self.ed.lines().iter().map(|l| l.len() + 1).sum::<usize>() - 1;
        self.go(b.at.min(most));
        self.show();
        self.top = b.top;
        self.calm = Some(self.cursor());
    }

    /// Vim's Ctrl-O and Ctrl-I: through the jumps on this page, and behind the last one to the page before.
    fn jump(&mut self, back: bool) {
        let was = self.ed.cursor();
        self.ed.key(Key::Ctrl(if back { 'o' } else { 'i' }));
        self.want = None;
        if self.ed.cursor() == was {
            self.go_back(back);
        }
    }

    /// Something for another program. Where it leads stands in the last row as soon as one is on the link.
    fn outside(&mut self, what: &str) {
        let with = std::env::var("PH_VIEW_OPEN").unwrap_or(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }.into());
        // Not from the folder of the page: "open" may take a file there that has the name of the address.
        let ok = std::process::Command::new(&with).arg(what).current_dir("/").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
        self.says = match ok {
            Ok(_) => format!("opened {what}"),
            Err(e) => format!("cannot run {with}: {e}"),
        };
    }

    /// Hand the block that one is on, or the address of a link, to who runs it, who shows it where one sees it. It never has this terminal, and the
    /// page does not wait for it for long.
    fn run(&mut self, command: &str, block: &str) {
        use std::process::{Command, Stdio};
        let (tell, told) = std::sync::mpsc::channel();
        let (command, block) = (command.to_string(), block.to_string());
        std::thread::spawn(move || {
            let go = || {
                let mut c = Command::new("/bin/sh").args(["-c", &command]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
                if let Some(mut i) = c.stdin.take() {
                    let _ = std::io::Write::write_all(&mut i, block.as_bytes());
                }
                c.wait_with_output()
            };
            let _ = tell.send(go());
        });
        self.says = match told.recv_timeout(Duration::from_secs(10)) {
            Ok(Ok(o)) => String::from_utf8_lossy(if o.status.success() { &o.stdout } else { &o.stderr }).lines().next().unwrap_or(if o.status.success() { "it runs" } else { "it did not run" }).into(),
            Ok(Err(e)) => format!("cannot run it: {e}"),
            Err(_) => "no answer after 10 s: look whether it runs before you try again".into(),
        };
    }

    /// The block for a shell that one is on, if there is somebody who runs it, or why it is not run. One reads first what
    /// runs: so it is in view from its first line to its last, and nothing in it looks like something else or like nothing.
    fn block(&self) -> Option<(String, Result<String, &'static str>)> {
        let command = self.with.run.clone()?;
        let (block, y, end) = self.page.shell(&self.text(), self.cursor())?;
        let (top, high) = (self.top as f64, self.size.cell.1 as f64);
        Some((command, match () {
            _ if !block.chars().all(seen) => Err("not run: it has characters that cannot be seen"),
            _ if y < top * high || end > (top + self.shown() as f64) * high => Err("not run: r runs a block that is in view from its first line to its last"),
            _ => Ok(block),
        }))
    }

    /// Where the next link is, or the one before: the one under the cursor, or the first after it. While one reads, a bar or a
    /// selection shows a whole paragraph, and at which letter of it the cursor is nobody sees: so it counts from the beginning
    /// of the paragraph that the cursor is in, if a link has not just been chosen.
    fn next_link(&self, on: bool, linkward: bool) -> Option<(usize, usize)> {
        let whole = self.locked && !linkward && self.ed.selection().is_none_or(|s| s.mode == 'V');
        let at = if whole { self.stop().0 } else { self.cursor() };
        let links = &self.page.links;
        let next = if on {
            links.iter().find(|l| if linkward { l.from > at } else { l.to > at }).or(links.first())
        } else {
            links.iter().rfind(|l| l.to <= at).or(links.last())
        };
        next.map(|l| (l.from, l.to))
    }

    /// Tab for a program that has a use of its own for it: to the next link of the paragraph one is at, or the one before.
    /// Says whether there was one.
    pub fn tab(&mut self, on: bool) -> bool {
        let busy = self.ask.is_some() || self.left.is_some() || self.waits();
        let (from, to) = self.stop();
        if busy || self.next_link(on, self.at_link).is_none_or(|l| l.0 < from || l.0 > to || self.at_link && (l.0 > self.cursor()) != on) {
            return false;
        }
        self.says.clear();
        self.step_link(on, self.at_link);
        true
    }

    /// To the next link on the page, or the one before.
    pub fn step_link(&mut self, on: bool, linkward: bool) {
        self.drop_count();
        let next = self.next_link(on, linkward);
        self.end_selection();
        let Some((from, to)) = next else {
            self.says = "no links on this page".into();
            return;
        };
        // On its first word, and not on the bracket before it.
        let words = page::plain(&self.text());
        self.go(words.iter().map(|w| w.1).find(|w| (from..to).contains(w)).unwrap_or(from));
        (self.at_link, self.chosen) = (true, None);
    }

    /// The same in fewer words, for a narrow pane: the longest first.
    fn refusals(&self) -> [String; 3] {
        let edit = self.with.edit.as_deref().unwrap_or_default();
        let command: Vec<&str> = edit.split(' ').take_while(|w| !w.contains('/')).collect();
        let name = edit.rsplit_once('/').map_or("", |p| p.1).trim_end_matches(['\'', '"']);
        let brief = format!("only to read   {}", self.way_out());
        [self.only_to_read(), if edit.is_empty() { brief.clone() } else { format!("only to read: {}   {}", [&command[..], &[name]].concat().join(" ").trim(), self.way_out()) }, brief]
    }

    /// How one leaves the page, as the last row says it.
    fn way_out(&self) -> String {
        self.with.closes.as_ref().map_or("q closes".into(), |(k, w)| format!("{k} {w}"))
    }

    fn only_to_read(&self) -> String {
        self.with.edit.as_ref().map_or(FIXED.into(), |e| format!("only to read here: {e} changes it")) + "   " + &self.way_out()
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
        if !self.layers || self.insert() || self.waits() || self.ed.recording().is_some() {
            return;
        }
        for _ in 0..200 {
            let (Some((k, before)), was) = (along, self.ed.cursor()) else { break };
            let text = &self.ed.lines()[was.0 - 1];
            let from = self.offset(was.0, 0);
            if text.is_empty() || self.page.near(from + was.1, from, from + text.len()) == Some(from + was.1) {
                return;
            }
            // In a table the next word may be none: an empty cell.
            if matches!(k, Key::Char('w' | 'W')) && text[was.1..].starts_with('|') && self.page.table(from).is_some() && let Some(at) = self.page.near(from + was.1, from, from + text.len()).filter(|at| *at > from + was.1) {
                return self.go(at);
            }
            // A word ends with its last letter, and not with the marks behind that.
            if matches!(k, Key::Char('e' | 'E')) && let Some(at) = (0..was.1).rev().find(|i| text.is_char_boundary(*i) && self.page.near(from + i, from, from + text.len()) == Some(from + i)).filter(|i| from + i > before) {
                return self.go(from + at);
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
        let columns = |p: (usize, usize)| self.ed.cells(&lines[p.0 - 1]).find(|c| c.0 >= p.1).map_or((p.1, p.1), |c| (c.1, c.1 + c.2 - 1));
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
                    let mut of = self.ed.cells(text).filter(|c| c.1 + c.2 > left && c.1 <= right).map(|c| c.0);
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
        self.ed.set_cursor(line, to - start);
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

    /// Half a view or a whole one: the view and the cursor go by the same height, whatever stands there. In something
    /// that is higher than that, as a picture, the cursor waits until the view has passed it.
    fn by_height(&mut self, n: i64) {
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let high = self.size.cell.1 as f64;
        // Over a long table of front matter the cursor is below the view.
        if r.y > (self.top + self.shown()) as f64 * high {
            return self.scroll(n);
        }
        let from = r.y.max(self.top as f64 * high) + 1.0;
        let to = self.page.row_at(from + n as f64 * high);
        let x = if self.ed.wanted_column() == END { f64::MAX } else { self.want.unwrap_or(r.x) };
        if to != row && let Some(at) = self.page.at_row(to, x, self.insert()) {
            self.go(at);
        }
        self.want = Some(x);
        let last = (self.page.height / high).ceil() as i64 - self.shown();
        self.top = (self.top + n).clamp(0, last.max(0));
        self.calm = Some(self.cursor());
    }

    /// The view goes up or down, and the cursor stays where it is as long as that is seen.
    /// How many rows are always seen above and below what one is at, where there are any.
    fn edge(&self) -> i64 {
        // Under a hand that drags the view goes along only at its very edge.
        if self.layers && !self.insert() && self.press.is_none() { self.shown() / VIEW_EDGE } else { 2 }
    }

    pub fn scroll(&mut self, by: i64) {
        let high = self.size.cell.1 as f64;
        let last = (self.page.height / high).ceil() as i64 - self.shown();
        self.top = (self.top + by).clamp(0, last.max(0));
        self.calm = Some(self.cursor());
        let Some((row, r, _)) = self.page.find(self.cursor()) else { return };
        let edge = self.edge().max(3);
        let (from, to) = (self.page.row_at((self.top + edge) as f64 * high), self.page.row_at((self.top + self.shown() - 1 - edge) as f64 * high));
        // Of a row with a comment under it only that may be left in the view: then rather the next one, if one sees it.
        let (top, end) = (self.top as f64 * high, (self.top + self.shown()) as f64 * high);
        let (y, next) = self.page.span(from);
        let from = if y < top && next + 4.0 * high < end && from + 1 < self.page.row_count() && next > top + edge as f64 * high { from + 1 } else { from };
        let to = if row < from && self.top > 0 { from } else if row > to && self.top < last { to } else { return };
        let x = self.want.unwrap_or(r.x);
        if let Some(at) = self.page.at_row(to, x, self.insert()) {
            // Over the table of the front matter the cursor waits on the first words, since in it there would be text.
            let front = page::front(&self.text()).filter(|end| at <= *end && self.cursor() > *end);
            let first = front.and_then(|end| (to + 1..=row).find_map(|n| self.page.at_row(n, x, self.insert()).filter(|at| *at > end)));
            self.go(first.unwrap_or(at));
            self.calm = Some(self.cursor());
        }
        self.want = Some(x);
    }

    /// Put in what was pasted, as it is: no line of it begins a list or an indent of its own.
    pub fn paste(&mut self, text: &str) {
        if let Some(a) = &mut self.ask {
            a.field.insert(text);
            return self.answer("");
        }
        if self.fixed {
            self.says = self.only_to_read();
            return;
        }
        let in_front = self.in_front();
        (self.locked, self.chosen) = (false, None);
        let typing = self.insert();
        if !typing {
            if self.waits() || self.ed.mode() != "n" {
                return;
            }
            if in_front { self.below_front() } else { self.ed.key(Key::Char('a')) }
        }
        self.stay_in_cell();
        let cell = self.for_cell(text);
        for c in cell.as_deref().unwrap_or(text).replace("\r\n", "\n").replace('\r', "\n").chars() {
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

    // ---- reading ----

    /// Back to reading, in the same place. What is not written yet stays, and one reads it as it is now.
    pub fn lock(&mut self) {
        (self.locked, self.at_link) = (true, false);
        self.calm = Some(self.cursor());
        if self.ed.text() != self.saved {
            self.says = "not written yet: :w writes".into();
        }
    }

    /// Up or down by paragraphs, titles, items and lines of code. In one that is longer than the view it goes on first.
    fn step_line(&mut self, n: i64) {
        let text = self.text();
        for _ in 0..n.abs().min(10_000) {
            let (from, to) = self.stop();
            let high = self.size.cell.1 as f64;
            if let Some(r) = self.page.band(from, to).filter(|_| n.abs() == 1 && self.comment().is_none()) {
                let (above, below) = ((r.y / high) as i64 - self.top, ((r.y + r.h) / high) as i64 - self.top - self.shown());
                if n > 0 && below >= 0 || n < 0 && above < 0 {
                    return self.scroll(n * (self.shown() / 2));
                }
            }
            let next = if n < 0 && self.comment().is_some() { Some(self.cursor()) } else { self.beside(&text, if n > 0 { to + 1 } else { from.wrapping_sub(1) }, n > 0) };
            if !self.step_to(n > 0, next) {
                // Over the first words there can be a table of front matter.
                return if n < 0 { self.scroll(-self.shown() / 2) };
            }
        }
    }

    /// The first place from here on that has words, down or up the page.
    fn beside(&self, text: &str, mut at: usize, down: bool) -> Option<usize> {
        while at <= text.len() {
            let (from, to) = self.page.stop(text, at);
            if let Some(first) = self.page.near(from, from, to.max(from + 1)).or_else(|| self.page.drawn(from).then_some(from)) {
                return Some(first);
            }
            // Always on, whatever the page says.
            at = if down { to.max(at) + 1 } else { from.min(at).wrapping_sub(1) };
        }
        None
    }

    /// While one reads the cursor is never on an empty line.
    fn land(&mut self, text: &str) {
        if !self.locked || self.at_link || self.waits() || self.ed.selection().is_some() || self.page.row_count() == 0 {
            return;
        }
        let (from, to) = self.stop();
        if self.page.near(from, from, to.max(from + 1)).is_none() && !self.page.drawn(from)
            && let Some(at) = self.beside(text, to + 1, true).or_else(|| self.beside(text, from.wrapping_sub(1), false))
        {
            self.go(at);
        }
    }

    /// Without what is before a command: a count, and the name of a register.
    fn command(waits: &str) -> &str {
        let mut named = waits.trim_start_matches(|c: char| c.is_ascii_digit());
        while let Some(r) = named.strip_prefix('"').filter(|r| !r.is_empty()) {
            named = r[r.chars().next().map_or(0, char::len_utf8)..].trim_start_matches(|c: char| c.is_ascii_digit());
        }
        named
    }

    /// End a count that the engine waits behind. A g and an Esc do that, and nothing else.
    fn drop_count(&mut self) {
        if !self.ed.unfinished_command().is_empty() {
            self.ed.key(Key::Char('g'));
            self.ed.key(Key::Esc);
        }
    }

    /// A key on a page that must not be changed: what only moves, searches, selects or copies goes on, and all else is
    /// refused, with the rest of its command. Says whether it was.
    fn refuse(&mut self, k: &str) -> bool {
        if self.eats > 0 && k != "\x1b" {
            self.eats = match k {
                _ if self.eats == 1 => 0,
                "i" | "a" | "f" | "F" | "t" | "T" | "g" | "'" | "`" | "[" | "]" => 1,
                k if k.chars().all(|c| c.is_ascii_digit()) => 2,
                _ => 0,
            };
            self.says = self.only_to_read();
            return true;
        }
        self.eats = 0;
        if let Some(c) = self.ed.command_line() {
            let what = c.trim_start_matches(':').trim();
            let fine = what.chars().all(|c| c.is_ascii_digit() || c == '$') || closes(what) || matches!(what, "e" | "e!" | "noh" | "nohlsearch");
            if matches!(k, "\r" | "\n") && c.starts_with(':') && !fine {
                self.ed.key(Key::Esc);
                self.says = self.only_to_read();
                return true;
            }
            return false;
        }
        let waits = self.ed.unfinished_command();
        let named = App::command(&waits);
        let visual = self.ed.selection().is_some();
        if !named.is_empty() {
            let fine = match named.chars().last() {
                Some('g') => matches!(k, "g" | "e" | "E" | "j" | "k" | "_" | "v" | "\x1b"),
                Some(']' | '[') => matches!(k, "c" | "l" | "(" | ")" | "{" | "}" | "[" | "]" | "'" | "`" | "\x1b"),
                Some('z') => matches!(k, "t" | "z" | "b" | "." | "-" | "\r" | "\x1b"),
                _ => true,
            };
            if !fine {
                self.eats = if matches!(k, "u" | "U" | "~" | "q" | "w" | "?" | "@") && named.ends_with('g') && !visual { 2 } else { 0 };
                self.ed.key(Key::Esc);
                self.says = self.only_to_read();
            }
            return !fine;
        }
        let along = matches!(k, "h" | "l" | "w" | "b" | "e" | "W" | "B" | "E" | "0" | "^" | "$" | "f" | "F" | "t" | "T" | ";" | "," | "%" | "/" | "?" | "n" | "N" | "*" | "#" | "v" | "V" | "\x16" | "\x1b[C" | "\x1b[D" | "`");
        let lines = matches!(k, "j" | "k" | "J" | "K" | "g" | "G" | "{" | "}" | "(" | ")" | "H" | "L" | "M" | "'" | "\x04" | "\x15" | "\x06" | "\x02" | "\x05" | "\x19" | "\x0f" | "\x1b[i" | "\x1b[A" | "\x1b[B" | "\x1b[H" | "\x1b[F" | "\x1b[5~" | "\x1b[6~" | "\x1b");
        let stays = matches!(k, "z" | "]" | "[" | "m" | "y" | "Y" | "\"" | ":" | "\x0c" | "\r" | "\t" | "\x1b[Z" | "\x7f") || k.chars().all(|c| c.is_ascii_digit());
        // The keys that close the page are for whoever asked for them.
        let ends = k == "q" || self.locked && self.with.ends.iter().any(|e| e.0 == k);
        if along || lines || stays || ends && (!visual || k == "q") || visual && matches!(k, "i" | "a" | "o") {
            return false;
        }
        self.drop_count();
        self.eats = match k {
            "r" | "@" => 1,
            "c" | "d" | "<" | ">" | "=" | "!" if !visual => 2,
            _ => 0,
        };
        self.says = self.only_to_read();
        true
    }

    /// The row of dashes in a table is not drawn, so the cursor does not stay there: it goes on the way it came.
    fn off_dashes(&mut self) {
        if !self.layers || self.insert() || self.waits() {
            return;
        }
        let n = self.ed.cursor().0;
        if n < 2 || self.page.table(self.offset(n, 0)) != Some(self.offset(n - 1, 0)) || self.page.table(self.offset(n - 1, 0)) != Some(self.offset(n - 1, 0)) {
            return;
        }
        let to = if self.came > n || n == self.ed.lines().len() { n - 1 } else { n + 1 };
        let start = self.offset(to, 0);
        let there = self.page.find(start).or(self.page.near(start, start, start + self.ed.lines()[to - 1].len().max(1)).and_then(|at| self.page.find(at)));
        let at = there.and_then(|(row, r, _)| self.page.at_row(row, self.want.unwrap_or(r.x), false)).unwrap_or(start);
        self.go(at);
    }

    /// A key on the row of a comment. Says whether it is done with.
    fn on_comment(&mut self, k: &str, doomed: bool) -> bool {
        let Some(i) = self.comment().filter(|_| self.ed.mode() == "n" && !self.waits()) else { return false };
        if self.locked && self.with.ends.iter().any(|e| e.0 == k) {
            return false;
        }
        match k {
            "\r" | "i" | "a" | "A" | "I" => self.ask(),
            "d" | "x" | "\x1b[3~" if doomed => {
                let c = self.comments.all[i].clone();
                self.says = self.comments.keep(Some(&c), Comment { says: String::new(), ..c.clone() }).err().unwrap_or("the comment is deleted".into());
                self.chosen = None;
            }
            "d" | "x" | "\x1b[3~" => (self.doomed, self.says) = (true, format!("{k} again deletes this comment").replace("\x1b[3~", "Delete")),
            "y" | "Y" => self.copied(&self.comments.all[i].says.clone()),
            "o" | "O" | "c" | "C" | "D" | "s" | "S" | "r" | "R" | "p" | "P" | "X" | "J" | "K" | "~" | "<" | ">" | "=" | "!" | "." | "\x01" | "\x18" | "\"" => self.says = "this is a comment: Enter edits it, dd deletes it".into(),
            _ => return false,
        }
        true
    }

    /// A key while one reads. Says whether it is done with. What goes up or down, searches, selects or copies stays in
    /// reading, and with all else one is in normal mode.
    fn read(&mut self, k: &str, linkward: bool) -> bool {
        if self.ed.command_line().is_some() {
            return false;
        }
        let waits = self.ed.unfinished_command();
        let named = App::command(&waits);
        if !named.is_empty() {
            self.locked = !(named.starts_with('g') && k != "g");
            return false;
        }
        let count = waits.parse::<i64>().unwrap_or(1);
        if let Some(s) = self.ed.selection() {
            match k {
                "j" | "k" if s.mode == 'V' && waits.is_empty() => self.extend(k == "j"),
                _ => {
                    // What changes the words that are selected.
                    self.locked = !matches!(k, "d" | "x" | "c" | "s" | "r" | "u" | "U" | "~" | "<" | ">" | "=" | "!" | "p" | "P" | "I" | "A" | "D" | "X" | "C" | "S" | "R" | "\x1b[3~");
                    return false;
                }
            }
            return true;
        }
        match k {
            _ if waits.is_empty() && !(k == "n" && self.lit) && self.with.ends.iter().any(|e| e.0 == k) => {
                if self.unsaved() {
                    return true;
                }
                self.ended = Some(format!("{k} {}", self.ed.cursor().0));
                self.quit = true;
            }
            "j" | "k" => {
                self.drop_count();
                self.step_line(if k == "j" { count } else { -count });
            }
            // From link to link, as in ph view.
            "\x1b[B" | "\x1b[A" => {
                self.step_link(k == "\x1b[B", linkward);
            }
            // Vim's V takes a line of the file, and a paragraph may be written in several.
            "V" if waits.is_empty() => {
                let here = self.stop();
                self.pick_all(here, here);
            }
            "\r" => {
                self.drop_count();
                match self.link(self.cursor()).filter(|_| linkward) {
                    Some(l) => self.enter_link(&l),
                    None => self.ask(),
                }
            }
            "\x1b[C" | "\x1b[D" if self.page.slide(self.cursor(), if k == "\x1b[C" { 0.3 } else { -0.3 }) => self.drop_count(),
            "\x7f" => {
                self.drop_count();
                self.go_back(true);
            }
            _ => {
                let stays = matches!(k, "g" | "G" | "{" | "}" | "(" | ")" | "H" | "L" | "M" | "'" | "`" | "\x04" | "\x15" | "\x06" | "\x02" | "\x05" | "\x19" | "\x0f" | "\x1b[i" | "\x1b[5~" | "\x1b[6~" | "\x1b" | "z" | "]" | "[" | "m" | "y" | "Y" | "\"" | ":" | "\x0c" | "/" | "?" | "n" | "N" | "*" | "#" | "u" | "\x12" | "v" | "V" | "\x16" | "q" | "\t");
                // A 0 behind a count belongs to it.
                self.locked = stays || k.chars().all(|c| c.is_ascii_digit()) && (k != "0" || !waits.is_empty());
                return false;
            }
        }
        true
    }

    /// The search goes on past what nobody sees. If there is nothing else, one stays where one was.
    fn past_unseen(&mut self, k: &str, was: usize) {
        let (text, first) = (self.text(), self.cursor());
        while self.ed.mode() == "n" && self.ed.command_line().is_none() && self.page.unseen(&text, self.cursor()) {
            self.ed.key(Key::Char(if k == "N" { 'N' } else { 'n' }));
            if self.cursor() == first {
                self.go(was);
                self.says = "found only in what the page does not show".into();
                break;
            }
        }
    }

    pub fn key(&mut self, k: &str) {
        // What goes no further than a screen, or is typed, needs only what is there. All else may lead anywhere.
        let near = self.ask.is_some() || self.insert() || self.ed.unfinished_command().is_empty() && matches!(k, "j" | "k" | "h" | "l" | "w" | "b" | "e" | "0" | "$" | "\r" | "\x1b" | "i" | "a" | "I" | "A" | "o" | "O" | "x" | "V" | "v" | "J" | "K" | "\x04" | "\x15" | "\x05" | "\x19" | "\x1b[A" | "\x1b[B" | "\t");
        if !near {
            self.rest(None);
        }
        let was = (self.chosen, self.cursor());
        let linkward = std::mem::take(&mut self.at_link);
        let page = self.disk.path.clone();
        self.came = self.ed.cursor().0;
        let seeks = matches!(k, "n" | "N") || k == "\r" && self.ed.command_line().is_some_and(|c| c.starts_with(['/', '?']));
        self.stay_in_cell();
        self.press_key(k, linkward);
        // The first half of ]l leaves the link chosen, or the second half would begin at the first one again.
        self.at_link |= linkward && matches!(&*self.ed.unfinished_command(), "]" | "[");
        self.stay_in_cell();
        if seeks && (self.locked || self.fixed) {
            self.past_unseen(k, was.1);
        }
        // Before the next key, which may come at once.
        if !self.insert() && self.ed.lines()[self.ed.cursor().0 - 1].chars().all(|c| "|-: >\t".contains(c)) {
            self.show();
        }
        // Who comes back stands on the link that led away.
        if matches!(k, "\x7f" | "\x0f") && self.ed.mode() == "n" && (self.disk.path != page || self.cursor() != was.1) {
            self.at_link = self.link(self.cursor()).is_some();
        }
        // Who goes elsewhere is no more on the row of the comment.
        if self.chosen.is_some() && self.ask.is_none() && self.chosen == was.0 && (self.cursor() != was.1 || self.ed.mode() != "n") {
            self.chosen = None;
        }
    }

    fn press_key(&mut self, k: &str, linkward: bool) {
        // A d on a comment counts for the very next key only.
        let doomed = std::mem::take(&mut self.doomed);
        self.says.clear();
        let fresh = std::mem::take(&mut self.told).is_some();
        if let Some(left) = &self.left {
            match k {
                "y" => {
                    let (text, newer) = (left.text.clone(), left.newer);
                    self.put(&text);
                    if newer {
                        self.disk.is_newer();
                    }
                    self.keep();
                    self.says = if newer { "the page is newer: :w! writes over it, :e! takes it" } else { "here they are, and not saved yet: :w saves, :e! goes back to the file" }.into();
                }
                "n" => self.says = {
                    let (at, home) = (left.aside().display().to_string(), std::env::var("HOME").unwrap_or_default());
                    format!("kept in {}", at.strip_prefix(&home).map_or(at.clone(), |r| format!("~{r}")))
                },
                _ => return,
            }
            // Where they could not be kept anew, the old copy is the only one, and stays.
            let kept = self.guard.as_ref().is_some_and(|g| g.holds(&self.ed.text()));
            if let Some(l) = self.left.take().filter(|_| k == "y" && kept) {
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
        // Where one only reads, q closes whatever was begun before it.
        if self.fixed && k == "q" && self.ed.command_line().is_none() {
            (self.eats, self.zed) = (0, false);
            if !self.ed.unfinished_command().is_empty() {
                self.ed.key(Key::Esc);
            }
        }
        let free = self.quiet();
        if std::mem::take(&mut self.zed) && matches!(k, "Z" | "Q") {
            // Vim's own keys to close.
            let line = if k == "Q" { ":q!\r" } else { ":x\r" };
            return line.chars().for_each(|c| self.press_key(&c.to_string(), false));
        }
        if free && self.eats == 0 && k == "Z" {
            self.zed = true;
            return;
        }
        if free && k == "\x03" {
            self.eats = 0;
            self.says = if self.locked || self.fixed || self.with.closes.is_some() { self.way_out() } else { ":q closes".into() };
            return;
        }
        // Also on the row of a comment, and in normal mode in place of Vim's C, which is c$ there.
        if free && self.eats == 0 && k == "C" && (self.locked || self.fixed || self.layers) {
            return self.ask_on_all();
        }
        if self.on_comment(k, doomed) {
            return;
        }
        // In Vim r changes a letter. On a block that can be run it does not.
        if k == "r" && free && self.locked && self.eats == 0 && let Some((command, block)) = self.block() {
            match block {
                Err(why) => self.says = why.into(),
                Ok(_) if fresh => self.says = "somebody else has just changed this page: look at it, then r again".into(),
                Ok(block) => self.run(&command, &block),
            }
            return;
        }
        if self.fixed && self.refuse(k) {
            return;
        }
        let waits = self.ed.unfinished_command();
        let begins = matches!(self.ed.mode().chars().next(), Some('n' | 'v' | 'V' | '\u{16}')) && App::command(&waits).is_empty() && self.ed.command_line().is_none();
        if self.layers && begins && matches!(k, "J" | "K") {
            self.drop_count();
            for _ in 0..waits.parse::<i64>().unwrap_or(1).min(10_000) {
                self.extend(k == "J");
            }
            return;
        }
        let idle = self.ed.mode() == "n" && waits.is_empty() && begins && self.ed.recording().is_none();
        if idle && k == "\t" && self.with.other.is_some() {
            self.lends = self.with.other.clone();
            return;
        }
        // Also with something selected, as after a drag.
        let chosen = self.ed.selection().is_some() && waits.is_empty() && self.ed.recording().is_none();
        if (idle || chosen) && k == "q" && (self.locked || self.fixed) && !self.with.ends.iter().any(|e| e.0 == k) {
            self.quit = self.with.closes.is_none() && !self.unsaved();
            return;
        }
        if idle && matches!(k, "\x0f" | "\x1b[i") {
            return self.jump(k == "\x0f");
        }
        // From link to link. Where Tab switches to another program, Down and Up do it.
        if (idle || chosen) && matches!(k, "\t" | "\x1b[Z") {
            return self.step_link(k == "\t", linkward);
        }
        let (in_front, locked) = (self.in_front(), self.locked);
        if self.locked && self.read(k, linkward) {
            return;
        }
        // Words go below the front matter. To change it one goes into it first.
        if in_front && !self.locked && !self.fixed && !matches!(k, ":" | "/" | "?" | "\x1b" | "q" | "Z") {
            match k {
                "i" | "I" | "a" | "A" | "o" | "O" => self.below_front(),
                "h" | "j" | "k" | "l" | "w" | "b" | "e" | "0" | "^" | "$" | "g" | "G" | "v" | "V" => self.shut = false,
                _ => (self.locked, self.says) = (locked, "i types below the front matter, k goes into it".into()),
            }
            return;
        }
        if k == "\x1b" && self.layers && !self.locked && self.ed.mode() == "n" && !self.waits() {
            return self.lock();
        }
        let mode = self.ed.mode();
        let moves = matches!(mode.chars().next(), Some('n' | 'v' | 'V' | '\u{16}')) && self.ed.recording().is_none();
        let waits = self.ed.unfinished_command();
        let digits = waits.trim_end_matches('g');
        let plain = digits.chars().all(|c| c.is_ascii_digit()) && waits.len() <= digits.len() + 1;
        let g = plain && waits.ends_with('g');
        let half = self.shown() / 2;
        if mode == "i" && self.type_in_table(k) {
            return;
        }
        let rows = match k {
            "j" | "\x1b[B" if moves && plain && (self.layers || g) => Some(1),
            "k" | "\x1b[A" if moves && plain && (self.layers || g) => Some(-1),
            "\x1b[B" if self.insert() && self.layers => Some(1),
            "\x1b[A" if self.insert() && self.layers => Some(-1),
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
            if n.abs() == 1 { self.by_lines(n * count) } else if self.layers { self.by_height(n) } else { self.by_rows(n) }
            return;
        }
        // Enter is one line down in Vim, which j does too. Beside Neovim it is that.
        if moves && waits.is_empty() && k == "\r" && self.layers && self.ed.command_line().is_none() {
            let link = self.link(self.cursor()).filter(|_| mode == "n" && linkward);
            return match link {
                Some(l) => self.enter_link(&l),
                None => self.ask(),
            };
        }
        if mode == "n" && moves && k == "\x7f" && waits.is_empty() && self.layers && !self.back.is_empty() {
            return self.go_back(true);
        }
        if moves && k == "l" && matches!(&*waits, "]" | "[") {
            self.ed.key(Key::Esc);
            if mode == "n" {
                self.step_link(waits == "]", linkward);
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
            // To the end of the cell in a table, as C and D are.
            "$" if mode == "no" && matches!(waits.as_str(), "c" | "d") => {
                self.ed.key(Key::Esc);
                let k = waits.to_uppercase();
                if !self.change_table(&k) && !self.change_empty(&k) {
                    self.type_text(&k);
                }
                true
            }
            "o" | "O" | "A" | "I" | "C" | "D" | "x" if normal && waits.is_empty() && self.change_table(k) => true,
            "i" | "a" | "I" | "A" | "s" | "C" | "D" | "x" | "X" | "\x1b[3~" if normal && waits.is_empty() && self.change_empty(k) => true,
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
            // On a page that one reads y has no other place to put it than the clipboard. Each time: the same words may be
            // wanted again after others. So a mark goes into the register, and what is there afterwards was copied.
            let yanks = (self.locked || self.fixed) && (matches!(k, Key::Char('y' | 'Y')) || self.ed.unfinished_command().contains('y'));
            let had = yanks.then(|| (self.ed.register('"'), self.selected().filter(|_| self.ed.mode() != "\u{16}")));
            if yanks {
                self.ed.set_register('"', "\0");
            }
            if k == Key::Enter && let Some(c) = self.ed.command_line().filter(|c| c.starts_with(['/', '?']) && c.len() > 1) {
                self.sought = c;
            }
            let before = self.cursor();
            self.ed.key(k);
            if let Some((had, picked)) = had {
                match self.ed.register('"') {
                    now if now == "\0" => self.ed.set_register('"', &had),
                    // As one reads it, without the marks. The cursor is where it begins, or in its first line.
                    now => {
                        let (text, n) = (self.text(), now.trim_end_matches('\n').len());
                        let begins = [self.cursor(), self.offset(self.ed.cursor().0, 0)].into_iter().find(|a| text.get(*a..a + n) == now.get(..n));
                        let picked = picked.or(begins.map(|a| (a, a + n)));
                        self.copied(&picked.map_or(now, |(a, b)| self.as_read(a, b)));
                    }
                }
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
            self.along = (goes && moves && waits.chars().all(|c| c.is_ascii_digit())).then_some((k, before));
        }
    }

    /// A part of the page as one reads it: without the marks, and a line of marks alone is none. An empty line stays one, so
    /// that two paragraphs are two.
    fn as_read(&self, from: usize, to: usize) -> String {
        let text = self.text();
        let (mut at, mut out) = (from, vec![]);
        for line in text.get(from..to).unwrap_or_default().split('\n') {
            let words = self.comments.words(at, at + line.len());
            if line.trim().is_empty() || !words.trim().is_empty() {
                out.push(words.trim_end().to_string());
            }
            at += line.len() + 1;
        }
        out.join("\n").trim_end().into()
    }

    fn copied(&mut self, words: &str) {
        // The page does not show control characters, so who pastes the words does not know of them.
        self.copies = Some(words.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect());
        self.says = "copied".into();
    }

    /// Lines after a colon that the engine leaves to us.
    pub fn host(&mut self) {
        while let Some(line) = self.ed.host_line().map(str::to_string) {
            let (name, force) = line.trim().strip_suffix('!').map_or((line.trim(), false), |n| (n, true));
            // The ways to say it that the hands know. Where one only reads there is nothing to write.
            let name = match name {
                _ if closes(name) && (self.fixed || name.starts_with('q')) => "q",
                _ if closes(name) => "wq",
                _ => name,
            };
            let mut ok = true;
            if matches!(name, "w" | "wq") && !force && self.disk.changed() {
                (self.says, ok) = (OTHERS.into(), false);
            } else if matches!(name, "w" | "wq") {
                let text = self.ed.text();
                match self.disk.save(&text) {
                    Ok(()) => {
                        self.says = "written".into();
                        self.saved = text;
                        // Its lines may have other numbers by now, and an agent may have answered since the last look.
                        self.hear();
                        if let Err(e) = self.comments.write() {
                            self.says = e;
                        }
                    }
                    Err(e) => (self.says, ok) = (e, false),
                }
            }
            match name {
                "q" | "wq" if ok && !force && self.unsaved() => ok = false,
                "q" | "wq" => self.quit = ok,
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

    /// Whether a report of the wheel goes the way of its swipe. No swipe is quite straight, so each has reports of the other
    /// way in it. What counts is how far the fingers went of late, since a column is only half as far as a row: a swipe is one
    /// sideways once it went 3 columns, and twice as far as up or down. It stays one until it is the other way round, or the fingers rest.
    fn leads(&mut self, sideways: bool) -> bool {
        let (cell, (last, mut across, mut along, mut aside)) = (self.size.cell, self.swipe);
        if last.is_none_or(|t| t.elapsed() > Duration::from_millis(300)) {
            (across, along, aside) = (0.0, 0.0, false);
        }
        across = across * 0.8 + if sideways { cell.0 as f64 } else { 0.0 };
        along = along * 0.8 + if sideways { 0.0 } else { cell.1 as f64 };
        aside = if aside { 2.0 * across > along } else { across > (3 * cell.0) as f64 && across > 2.0 * along };
        self.swipe = (Some(Instant::now()), across, along, aside);
        aside == sideways
    }

    pub fn mouse(&mut self, b: u32, x: f64, y: f64, press: bool) {
        self.doomed = false;
        self.came = self.ed.cursor().0;
        if b == 0 && press {
            self.says.clear();
        }
        match b {
            64..=67 if !self.leads(b > 65) => {}
            // A terminal sends one for each row that the fingers go.
            64 => self.scroll(-1),
            65 => self.scroll(1),
            // And one for each column sideways, over something that is wider than the page.
            66 | 67 => {
                let row = self.page.row_at(y + (self.top * self.size.cell.1 as i64) as f64);
                if let Some(at) = self.page.at_row(row, 0.0, false) {
                    let column = 1.0 / self.size.cols as f64;
                    self.page.slide(at, if b == 67 { column } else { -column });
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
            0 if press && !self.waits() => {
                let down = y + (self.top * self.size.cell.1 as i64) as f64;
                let row = self.page.row_at(down);
                // A click on a comment changes it.
                if !self.insert() && let Some((i, _)) = self.page.box_of(|i, r| i < self.comments.all.len() && x >= r.x && x < r.x + r.w && down >= r.y && down < r.y + r.h) {
                    self.end_selection();
                    self.over_comment(i);
                    return self.ask();
                }
                if self.ed.mode() == "n" && let Some(at) = self.page.box_at(row, x) {
                    if self.fixed {
                        self.says = self.only_to_read();
                        return;
                    }
                    self.tick(at);
                    // The page stays too, or a second click there would tick another task.
                    self.calm = Some(self.cursor());
                    return;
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
                    // What is under the pointer stays there.
                    self.calm = Some(self.cursor());
                    (self.want, self.at_link, self.chosen) = (None, false, None);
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
                self.calm = Some(self.cursor());
                // One click on a link opens it. A second one or a drag takes words.
                let link = self.press.take().and_then(|p| p.3).filter(|_| self.ed.mode() == "n" && self.clicked.3 == 1);
                if let Some(l) = link {
                    self.follow(&l);
                } else if let Some((from, to)) = self.selected().filter(|_| self.layers) {
                    // As in ph view: what was dragged over is copied, as one reads it.
                    self.copied(&self.as_read(from, to));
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
    /// The last row on the colours of its mode, so that one sees it without reading: the three that lead while one reads, as
    /// in the frames of ph, and else one colour that changes a little along the row. The first letters are the name of the mode.
    ///
    /// Each colour is so dark that the letters have a contrast of 5.5 at least.
    fn painted(&self, mode: &str, text: &str, name: usize) -> String {
        const INK: page::Rgb = (236, 233, 245);
        let along: &[page::Rgb] = match mode {
            "READING" => &page::lead().map(|k| page::under(k, INK)),
            "NORMAL" => &[(67, 33, 141), (93, 60, 140)],
            "INSERT" | "REPLACE" => &[(106, 85, 0), (105, 57, 0)],
            "COMMENT" => &[(141, 55, 17), (136, 19, 58)],
            _ => &[(0, 72, 140), (0, 84, 84)],
        };
        let (mut out, mut was) = (String::new(), None);
        for (i, c) in text.chars().enumerate() {
            let at = i as f64 / self.size.cols.max(1) as f64 * (along.len() - 1) as f64;
            let (a, b) = (along[at as usize], along[(at as usize + 1).min(along.len() - 1)]);
            let ground = page::mix(a, b, at.fract());
            let ink = if i < name { (1, (255, 255, 255)) } else { (22, INK) };
            if was != Some((ground, ink)) {
                let (weight, k) = ink;
                out += &format!("\x1b[{weight};38;2;{};{};{};48;2;{};{};{}m", k.0, k.1, k.2, ground.0, ground.1, ground.2);
                was = Some((ground, ink));
            }
            out.push(c);
        }
        out
    }

    /// Whether something that is selected is between two heights of the page. ph looks for its colour only in rows whose
    /// picture cells are bold, and who draws the rows makes them so.
    pub fn picked_in(&self, from: f64, to: f64) -> bool {
        self.picked().iter().any(|p| p.y < to && p.y + p.h > from)
    }

    pub fn status(&self) -> (String, Option<usize>) {
        if let Some(l) = &self.left {
            let lines = l.text.lines().count();
            let ask = if l.newer {
                // Both keys are seen in 80 columns too.
                format!("Words never saved, and the page has changed since.  y takes  n leaves them  (from {}, {lines} lines)", l.ago)
            } else {
                format!("Words that were never saved, from {} ({lines} lines).  y takes them  n leaves them", l.ago)
            };
            return (format!("\x1b[38;2;255;94;135m {}", fit(&ask, self.size.cols.saturating_sub(2))), None);
        }
        let name = match self.ed.mode().chars().next() {
            _ if self.ask.is_some() => "COMMENT",
            Some('n') if self.locked => "READING",
            Some('i') => "INSERT",
            Some('R') => "REPLACE",
            Some('v') => "VISUAL",
            Some('V') => "V-LINE",
            Some('\u{16}') => "V-BLOCK",
            _ => "NORMAL",
        };
        if let Some(c) = self.ed.command_line() {
            return (self.painted(name, &c, 0), Some(c.chars().count()));
        }
        let mut file = self.disk.path.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
        // An ID says nothing to a person, and the title of the page does.
        if file.strip_suffix(".md").is_some_and(hex) && let Some(at) = self.page.first_title() {
            let (from, to) = self.page.stop(&self.text(), at);
            file = self.comments.words(from, to).chars().take(40).collect();
        }
        file.retain(|c| !c.is_control());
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
            let tab = match (&self.with.other, self.locked) {
                (None, _) => "Tab",
                (_, true) => "Down",
                _ => "]l",
            };
            let (on, all_of) = (self.comment(), self.comments.all.len());
            let few = match all_of {
                _ if self.ed.selection().is_some() => "Enter comments   ".into(),
                _ if on.is_some() => format!("comment {} of {all_of}   Enter edits it   dd deletes it   ", on.unwrap_or(0) + 1),
                _ if self.locked && self.block().is_some_and(|b| b.1.is_ok()) => "r runs it   Enter comments   ".into(),
                _ if self.locked && self.page.wide(self.cursor()) => "← → move it   Enter comments   ".into(),
                _ if let Some(l) = link => {
                    let mut leads: String = l.leads.chars().filter(|c| seen(*c)).collect();
                    if let Some((i, _)) = leads.char_indices().nth(self.size.cols / 3) {
                        leads.replace_range(i.., "...");
                    }
                    if self.at_link { format!("Enter opens {leads}   ") } else { format!("Enter comments   {tab}, then Enter opens {leads}   ") }
                }
                _ if !self.back.is_empty() => "Backspace goes back   Enter comments   ".into(),
                0 if !self.page.links.is_empty() => format!("{tab} next link   Enter comments   "),
                0 => "Enter comments   ".into(),
                1 => "]c 1 comment   Enter comments   ".into(),
                n => format!("]c {n} comments   Enter comments   "),
            };
            // It is the first one, so it goes first where there is no room.
            let few = if self.ed.selection().is_none() { format!("C comments on all of it   {few}") } else { few };
            match &self.ask {
                Some(a) if a.sure && a.was.is_some() => "Escape again leaves it as it was   any other key goes on".into(),
                Some(a) if a.sure => "Escape again deletes it   any other key goes on".into(),
                Some(_) => "Enter finishes it   alt+Enter new line   Escape deletes it".into(),
                None if self.locked => {
                    let ends: String = self.with.ends.iter().map(|(k, w)| format!("{k} {w}   ")).collect();
                    let other = self.with.other.as_ref().map_or(String::new(), |_| format!("{}   ", self.with.switches.as_deref().unwrap_or("Tab switches")));
                    format!("{few}{ends}{other}{}{}   {n}/{all}", if self.fixed { "" } else { "i types   " }, self.way_out())
                }
                None if self.insert() => format!("Escape ends typing   {n}/{all}"),
                None => format!("{few}{}   {n}/{all}", if self.ed.selection().is_some() { "Escape lets go" } else { "Escape goes back to reading" }),
            }
        };
        let line = format!(" {name}  {file}{plus}  {}", self.ed.unfinished_command());
        let room = self.size.cols.saturating_sub(line.chars().count() + 1);
        // In a narrow pane the last hints stay: how to close, and where one is.
        let short = if says == self.only_to_read() { self.refusals().into_iter().find(|s| s.chars().count() <= room) } else { None };
        let mut says = short.as_deref().unwrap_or(&says);
        while says.chars().count() > room && let Some((_, rest)) = says.split_once("   ") {
            says = rest;
        }
        // What stands in a page never reaches the terminal as a command.
        let says: String = says.chars().filter(|c| !c.is_control()).take(room).collect();
        (self.painted(name, &format!("{line}{says:>room$}"), 1 + name.len()), None)
    }
}
