// What a Markdown editor does by itself: lists, quotes and tasks go on from one line to the next, and an
// item moves in and out with what is under it. All of it is typed into the engine as keys, so undo, "."
// and macros see it as if a person had typed it, and Vim's own keys stay as they are.
use crate::app::App;
use rustvim_engine::Key;

/// What stands before the words of a line. Each number is a byte in the line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead<'a> {
    line: &'a str,
    /// Behind the marks of a quote.
    quote: usize,
    /// Behind the blanks, where the "-" or the number is.
    mark: usize,
    /// Behind the "- " or the "1. ".
    item: usize,
    /// Behind the "[ ] " as well.
    pub words: usize,
}

pub fn blanks(s: &str) -> usize {
    s.bytes().take_while(|b| *b == b' ' || *b == b'\t').count()
}

pub fn lead(line: &str) -> Option<Lead<'_>> {
    let mut quote = 0;
    while let n = blanks(&line[quote..]) && n < 4 && line[quote + n..].starts_with('>') {
        quote += n + 1;
        quote += line[quote..].starts_with(' ') as usize;
    }
    let mark = quote + blanks(&line[quote..]);
    let rest = &line[mark..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let sign = if rest.starts_with(['-', '*', '+']) {
        1
    } else if (1..10).contains(&digits) && rest[digits..].starts_with(['.', ')']) {
        digits + 1
    } else {
        0
    };
    let behind = blanks(&rest[sign..]);
    if sign == 0 || behind == 0 && rest.len() > sign {
        return (quote > 0).then_some(Lead { line, quote, mark: quote, item: quote, words: quote });
    }
    // More than four blanks begin a block of code in the item.
    let item = mark + sign + if behind > 4 { 1 } else { behind };
    let task = ["[ ] ", "[x] ", "[X] "].iter().any(|t| line[item..].starts_with(t)) || ["[ ]", "[x]", "[X]"].contains(&&line[item..]);
    Some(Lead { line, quote, mark, item, words: (item + if task { 4 } else { 0 }).min(line.len()) })
}

impl Lead<'_> {
    pub fn is_item(&self) -> bool {
        self.item > self.quote
    }

    /// The state of a task, the letter between its brackets.
    pub fn task(&self) -> Option<usize> {
        (self.words > self.item).then_some(self.item + 1)
    }

    fn number(&self) -> Option<u64> {
        self.line[self.mark..self.item].split(['.', ')']).next()?.parse().ok()
    }

    /// What the next item begins with.
    fn next(&self, by: u64) -> String {
        let mut s = self.line[..self.mark].to_string();
        let mark = self.line[self.mark..self.item].trim_end();
        match self.number() {
            Some(n) => s += &format!("{}{} ", n + by, &mark[mark.len() - 1..]),
            None if self.is_item() => s += &format!("{mark} "),
            None => {}
        }
        s + if self.task().is_some() { "[ ] " } else { "" }
    }

    fn deep(&self) -> usize {
        self.mark - self.quote
    }

    fn empty(&self) -> bool {
        self.line[self.words..].trim().is_empty()
    }
}

/// A line that begins or ends a block of code.
pub fn fence(line: &str) -> Option<&str> {
    let s = line.trim_start_matches([' ', '\t', '>']);
    let c = s.chars().next().filter(|c| "`~".contains(*c))?;
    let n = s.len() - s.trim_start_matches(c).len();
    (n > 2 && !s[n..].contains('`')).then(|| &s[..n])
}

impl App {
    pub fn at(&self) -> (usize, usize) {
        self.ed.cursor()
    }

    pub fn line(&self, n: usize) -> &str {
        n.checked_sub(1).and_then(|i| self.ed.lines().get(i)).map_or("", |l| l)
    }

    fn kind_here(&mut self) -> bool {
        self.show();
        self.page.prose(self.cursor())
    }

    pub fn type_text(&mut self, s: &str) {
        s.chars().for_each(|c| self.ed.key(Key::Char(c)));
    }

    /// Backspace as far as a byte of the line. In the indent one key takes several blanks.
    pub fn back_to(&mut self, byte: usize) {
        while self.at().1 > byte {
            let was = self.at();
            self.ed.key(Key::Backspace);
            if self.at().0 != was.0 || self.at().1 >= was.1 {
                break;
            }
        }
    }

    /// What the line after or before this one begins with. A list whose items all have one number goes on so.
    fn goes_on(&self, n: usize, by: u64) -> Option<String> {
        let l = lead(self.line(n))?;
        let before = (1..n).rev().map(|n| self.line(n)).take_while(|t| !t.trim().is_empty()).filter_map(lead).find(|b| b.deep() <= l.deep());
        let same = before.is_some_and(|b| b.deep() == l.deep() && b.number() == l.number());
        Some(l.next(if same { 0 } else { by }))
    }

    /// Type what a new line begins with, but for the indent that Vim gave it.
    pub fn begin(&mut self, start: &str) {
        let (n, b) = self.at();
        let has = self.line(n)[..b].to_string();
        match start.strip_prefix(&has) {
            Some(rest) => self.type_text(&rest.to_string()),
            None => {
                self.back_to(0);
                self.type_text(start);
            }
        }
    }

    /// o and O in a list or a quote. Says whether it did something.
    pub fn open(&mut self, c: char) -> bool {
        if !self.kind_here() {
            return false;
        }
        let Some(start) = self.goes_on(self.at().0, (c == 'o') as u64) else { return false };
        self.ed.key(Key::Char(c));
        if self.insert() {
            self.begin(&start);
        }
        true
    }

    /// Enter while one types.
    pub fn enter(&mut self) -> bool {
        let (n, b) = self.at();
        let line = self.line(n).to_string();
        // The end of a block of code comes with its beginning.
        if b == line.len() && let Some(f) = fence(&line) && self.ed.lines().iter().filter(|l| fence(l).is_some()).count() % 2 == 1 {
            let before = line[..line.len() - line.trim_start_matches([' ', '\t', '>']).len()].to_string();
            let f = f.to_string();
            self.ed.key(Key::Enter);
            self.begin(&before);
            self.ed.key(Key::Enter);
            self.begin(&(before.clone() + &f));
            self.ed.key(Key::Up);
            self.ed.key(Key::End);
            let has = self.at().1;
            if has < before.len() {
                self.type_text(&before[has..]);
            }
            return true;
        }
        let Some(l) = lead(&line).filter(|l| b >= l.words) else { return false };
        if !self.kind_here() {
            return false;
        }
        if !l.empty() {
            let start = self.goes_on(n, 1).unwrap_or_default();
            self.ed.key(Key::Enter);
            self.begin(&start);
            return true;
        }
        // Nothing was written here, so the list ends, or goes on one step further out.
        let outer = if l.is_item() { self.outer(n).and_then(|p| self.goes_on(p, 1)) } else { None };
        self.back_to(if l.is_item() { l.quote } else { 0 });
        if let Some(start) = outer {
            self.begin(&start);
        }
        true
    }

    /// In an item with no words yet: what types goes behind its marks, and there is no letter to delete.
    pub fn change_empty(&mut self, k: &str) -> bool {
        let (n, _) = self.at();
        let line = self.line(n).to_string();
        if !lead(&line).is_some_and(|l| l.is_item() && l.words >= line.len()) || !self.kind_here() {
            return false;
        }
        if matches!(k, "i" | "a" | "I" | "A" | "s" | "C") {
            self.type_text(if line.ends_with(' ') { "A" } else { "A " });
        }
        true
    }

    /// Backspace right behind the mark of an item takes the mark as a whole, as it stands in the margin.
    pub fn backspace(&mut self) -> bool {
        let (n, b) = self.at();
        let line = self.line(n).to_string();
        let Some(l) = lead(&line).filter(|l| l.is_item() && b == l.words) else { return false };
        if !self.kind_here() {
            return false;
        }
        self.back_to(l.mark);
        true
    }

    /// The item that the item in a line belongs to.
    fn outer(&self, n: usize) -> Option<usize> {
        let deep = lead(self.line(n))?.deep();
        (1..n).rev().find(|i| lead(self.line(*i)).is_some_and(|l| l.is_item() && l.deep() < deep)).filter(|_| deep > 0)
    }

    /// Tab and Shift+Tab while one types: the item goes in or out, with all that is under it.
    pub fn shift(&mut self, inward: bool) -> bool {
        let (n, b) = self.at();
        let line = self.line(n).to_string();
        let Some(l) = lead(&line).filter(Lead::is_item) else { return false };
        if !self.kind_here() {
            return false;
        }
        let deep = l.deep();
        // The items above it, up to where the list begins.
        let above = |i: &usize| lead(self.line(*i)).filter(|a| a.is_item() && a.quote == l.quote);
        let new = if inward {
            let Some(p) = (1..n).rev().find(|i| above(i).is_some_and(|a| a.deep() <= deep)) else { return true };
            let a = above(&p).expect("found above");
            if a.deep() < deep {
                return true;
            }
            a.item - a.quote
        } else {
            if deep == 0 {
                return true;
            }
            self.outer(n).and_then(|p| above(&p)).map_or(0, |a| a.deep())
        };
        // It goes on from the item before it that is as deep, and else it is the first one.
        let before = (1..n).rev().take_while(|i| above(i).is_none_or(|a| a.deep() >= new)).find(|i| above(i).is_some_and(|a| a.deep() == new));
        let number = l.number().map(|_| before.and_then(|p| above(&p)).and_then(|a| a.number()).map_or(1, |n| n + 1));
        let sign = line[l.mark..l.item].to_string();
        let sign = match number {
            Some(n) => format!("{n}{}", &sign[sign.len() - sign.trim_start_matches(|c: char| c.is_ascii_digit()).len()..]),
            None => sign,
        };
        let start = format!("{}{}{sign}{}", &line[..l.quote], " ".repeat(new), &line[l.item..l.words]);
        let last = (n + 1..=self.ed.lines().len())
            .take_while(|i| self.line(*i).trim().is_empty() || self.line(*i).len() > l.quote && blanks(&self.line(*i)[l.quote..]) > deep)
            .filter(|i| !self.line(*i).trim().is_empty())
            .last()
            .unwrap_or(n);
        if last == n && b == l.words {
            self.back_to(l.quote);
            self.begin(&start);
            return true;
        }
        // Vim's block of columns does it for all the lines in one step.
        let words = b.saturating_sub(l.words);
        self.ed.key(Key::Esc);
        // An empty line stays empty: it is too short for a block that begins one column further in.
        let gaps = new > deep && (n..last).any(|i| self.line(i).len() <= l.quote);
        if gaps {
            self.type_text("j");
        }
        self.type_text(&format!("{}|", l.quote + 1 + gaps as usize));
        self.ed.key(Key::Ctrl('v'));
        if last > n + gaps as usize {
            self.type_text(&format!("{}j", last - n - gaps as usize));
        }
        if new > deep {
            self.type_text("I");
            self.type_text(&" ".repeat(new - deep));
            self.ed.key(Key::Esc);
            if gaps {
                self.type_text(&format!("k{}|i", l.quote + 1));
                self.type_text(&" ".repeat(new - deep));
                self.ed.key(Key::Esc);
            }
        } else {
            if deep - new > 1 {
                self.type_text(&format!("{}l", deep - new - 1));
            }
            self.type_text("\"_d");
        }
        let was = l.item - l.mark;
        if number.is_some() && line[l.mark..l.item] != sign {
            self.type_text(&format!("{}|\"_c{}l", l.quote + new + 1, was));
            self.type_text(&sign);
            self.ed.key(Key::Esc);
        }
        let to = start.len() + words;
        if to >= self.line(self.at().0).len() {
            self.type_text("A");
        } else {
            let line = self.offset(self.at().0, 0);
            self.go(line + to);
            self.type_text("i");
        }
        true
    }

    /// A click on the box of a task.
    pub fn tick(&mut self, at: usize) {
        let n = self.ed.text()[..at].matches('\n').count() + 1;
        let Some(byte) = lead(self.line(n)).and_then(|l| l.task()) else { return };
        let done = self.line(n)[byte..].starts_with(' ');
        self.go(self.offset(n, byte));
        self.type_text(if done { "rx" } else { "r " });
    }
}
