// Spike 1: the finished page of a Markdown file, edited with Vim's keys. The engine holds the text
// and does the keys, page.rs lays it out, and this is what is between them and the terminal.
mod code;
mod lists;
mod page;
mod term;

use engine::{Editor, Key, cells};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use page::{Eye, Marks, Page, Rect};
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
}

impl App {
    fn new(file: PathBuf, text: String, size: Size) -> App {
        let page = Page::new(size.cols * size.cell.0, size.unit());
        let mut a = App { ed: Editor::new(&text), file, saved: text, page, size, top: 0, marks: Marks::One, along: None, by_row: true, want: None, says: String::new(), quit: false, lit: false };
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
        let Some((_, r, _)) = self.page.find(self.cursor()) else { return };
        let high = self.size.cell.1 as f64;
        let (a, b) = ((r.y / high) as i64, ((r.y + r.h) / high) as i64);
        let last = (self.page.height / high).ceil() as i64 - self.shown();
        self.top = self.top.max(b + 3 - self.shown()).min(a - 2).min(last.max(self.top.min(last))).max(0);
        if a < self.top || b >= self.top + self.shown() {
            self.top = (a - 2).max(0);
        }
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
            0 if press && self.ed.command_line().is_none() && self.ed.unfinished_command().is_empty() => {
                let row = self.page.row_at(y + (self.top * self.size.cell.1 as i64) as f64);
                if self.ed.mode() == "n" && let Some(at) = self.page.box_at(row, x) {
                    return self.tick(at);
                }
                if let Some(at) = self.page.at_row(row, x, self.insert()) {
                    self.go(at);
                    self.want = None;
                }
            }
            _ => {}
        }
    }

    fn foot(&self) -> (String, Option<usize>) {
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
            format!("Tab  marks: {}   {n}/{all}", self.marks.name())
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
        let (picked, found) = (a.picked(), a.found());
        let cursor = a.page.find(a.cursor()).map(|c| (c.1, !a.insert())).filter(|_| a.ed.command_line().is_none());
        let (mut s, mut after) = (String::new(), String::new());
        let strips = a.top.div_euclid(ROWS as i64)..=(a.top + a.shown() - 1).div_euclid(ROWS as i64);
        for n in strips.clone() {
            let top = n as f64 * high as f64;
            let sign = a.page.sign(top, high as f64, &picked, &found, cursor);
            if self.strips.get(&n).is_some_and(|s| s.0 == sign) {
                continue;
            }
            let id = self.next;
            self.next += 1;
            let file = self.tmp.join(format!("{id}.rgba"));
            let _ = std::fs::write(&file, a.page.strip(top, high, &picked, &found, cursor));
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
        for y in 0..a.shown() {
            let (n, r) = ((a.top + y).div_euclid(ROWS as i64), (a.top + y).rem_euclid(ROWS as i64));
            s += &format!("\x1b[{};1H{}", y + 1, term::place(self.strips[&n].1, r as usize, a.size.cols));
        }
        let (foot, at) = a.foot();
        s += &format!("\x1b[{};1H\x1b[0m{foot}\x1b[0m\x1b[K", a.size.rows);
        if let Some(x) = at {
            s += &format!("\x1b[{};{}H\x1b[?25h", a.size.rows, x + 1);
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

fn run(file: PathBuf, text: String) -> Result<(), String> {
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
    tty.write("\x1b[?1049h\x1b[?25l\x1b[?1000h\x1b[?1006h\x1b[?1016h\x1b[?2004h\x1b[>1u");
    let mut a = App::new(file, text, size);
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
    s.tty.write(&(after + "\x1b[<u\x1b[?2004l\x1b[?1016l\x1b[?1006l\x1b[?1000l\x1b[?25h\x1b[?1049l"));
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
    let (mut trace, mut lines) = (false, false);
    let (mut cols, mut rows) = (100, 40);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--keys" => keys = args.next(),
            "--shot" => shot = args.next(),
            "--out" => out = args.next(),
            "--each" => each = true,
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
        if let Err(e) = run(file, text) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    };
    let size = Size { cols, rows, cell: (16, 33) };
    let mut a = App::new(file, text, size);
    a.marks = marks;
    a.by_row = !lines;
    let (mut times, mut hidden, mut beside, mut strips) = (vec![], 0, 0, HashMap::new());
    for k in typed(&keys) {
        let t = Instant::now();
        a.key(&k);
        a.show();
        let laid = t.elapsed();
        let (picked, found, cursor) = (a.picked(), a.found(), a.page.find(a.cursor()).map(|c| (c.1, !a.insert())));
        let high = ROWS * 33;
        let mut drawn = 0;
        for n in a.top.div_euclid(ROWS as i64)..=(a.top + a.shown() - 1).div_euclid(ROWS as i64) {
            let sign = a.page.sign((n as usize * high) as f64, high as f64, &picked, &found, cursor);
            if strips.insert(n, sign) != Some(sign) {
                std::hint::black_box(a.page.strip((n as usize * high) as f64, high, &picked, &found, cursor));
                drawn += 1;
            }
        }
        if trace {
            // What Neovim is asked too, one line for each key.
            let text = a.ed.lines().join("\n").replace('\\', "\\\\").replace('\n', "\\n");
            println!("=\t{}\t{} {}\t{}\t{:.0}", a.ed.mode().replace('\u{16}', "^V"), a.ed.cursor().0, a.ed.cursor().1, text, a.page.height);
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        let seen = if marks == Marks::Typing && !a.insert() { a.seen() } else { a.page.find(a.cursor()).is_some_and(|c| c.2) };
        hidden += !seen as usize;
        // From the place in the file to the page and back is the same place. Marks in the margin are passed over,
        // and so are the place behind a line and the spaces before it.
        let row = a.page.find(a.cursor()).map(|c| (c.0, c.1.x));
        let back = row.and_then(|(row, x)| a.page.at_row(row, x, a.insert()));
        let margin = row.and_then(|(row, _)| a.page.at_row(row, 0.0, a.insert())).is_some_and(|text| a.cursor() < text);
        let (line, byte) = a.ed.cursor();
        let text = &a.ed.lines()[line - 1];
        let behind = byte >= text.len() || text[..byte].trim_matches([' ', '>']).is_empty() || lists::lead(text).is_some_and(|l| byte < l.words);
        let off = seen && !margin && !behind && back != Some(a.cursor());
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
        let cursor = a.page.find(a.cursor()).map(|c| (c.1, !a.insert()));
        let px = a.page.strip((a.top * 33) as f64, h, &a.picked(), &a.found(), cursor);
        let _ = std::fs::write(f, png(px, w, h).unwrap_or_default());
    }
}
