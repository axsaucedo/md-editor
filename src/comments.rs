// Comments on parts of the page. They are in a file beside it, in a form that a person and an agent can read, and
// never in the page itself:
//
//     plan.md:12: What he says about it.
//         Its other lines are set in.
//         > the text it is about
//
// Here each one hangs on its place in the text and goes with it as that changes. The file has the line
// and the text, and from those it is found again.
use crate::code::language;
use crate::page::letters;
use std::path::{Path, PathBuf};

/// What a comment on the whole page has in the file in place of the words it is about.
pub const WHOLE: &str = "On the whole page";

#[derive(Clone, Default, PartialEq)]
pub struct Comment {
    /// The part of the page it is about. Empty when that text is gone.
    pub from: usize,
    pub to: usize,
    pub says: String,
    pub quote: String,
}

impl Comment {
    /// One on the whole page, which stands at its end.
    pub fn whole(text: &str) -> Comment {
        let end = text.trim_end().len();
        Comment { from: end, to: end, says: String::new(), quote: WHOLE.into() }
    }

    /// Whether it is this one. Its words on the page may have changed since, or its place.
    pub fn is(&self, other: &Comment) -> bool {
        self.says == other.says && (self.quote == other.quote || (self.from, self.to) == (other.from, other.to))
    }
}

/// The letters of a page with their places: all, and those that are no blanks.
type Letters = (Vec<(char, usize)>, Vec<(char, usize)>);

fn seen(text: &str, code: bool) -> Letters {
    let all = letters(text, code);
    let dense = all.iter().copied().filter(|c| !c.0.is_whitespace()).collect();
    (all, dense)
}

#[derive(Default)]
pub struct Comments {
    pub all: Vec<Comment>,
    page: PathBuf,
    /// It is no Markdown.
    code: bool,
    /// It is a diff, and what is said is about the files in it.
    diff: bool,
    pub file: PathBuf,
    /// Somebody has named the file, so it stays when it is empty: its name is taken.
    named: bool,
    /// The file as we know it. If it is another one now, somebody else wrote, and that is what counts.
    known: String,
    /// What is in it about other pages, or is no comment.
    rest: String,
    /// The text of the page that the places belong to, and the letters one sees of it. To find them the whole page is read,
    /// so that is done once for each text and not for each comment.
    text: String,
    page_letters: std::cell::OnceCell<Letters>,
    /// The one that is being typed, and the one it takes the place of.
    draft: Option<Comment>,
    was: Option<Comment>,
}

/// For each line of a diff the file that it is about, the line of that as it is now, and whether it has that line.
pub fn places(diff: &str) -> Vec<(String, usize, bool)> {
    let (mut file, mut line, mut left) = (String::new(), 1, (0, 0));
    let number = |s: &str| {
        let (a, n) = s.split_once(',').unwrap_or((s, "1"));
        (a.trim_start_matches(['-', '+']).parse().unwrap_or(1), n.parse().unwrap_or(0))
    };
    diff.split('\n').map(|l| {
        if left.0 > 0 || left.1 > 0 {
            let here = (file.clone(), line, l.starts_with([' ', '+']));
            let (old, new) = (!l.starts_with('+') && !l.starts_with('\\'), !l.starts_with('-') && !l.starts_with('\\'));
            left = (left.0 - (old && left.0 > 0) as usize, left.1 - (new && left.1 > 0) as usize);
            line += new as usize;
            return here;
        }
        if let Some(f) = l.strip_prefix("--- a/").or(l.strip_prefix("+++ b/")) {
            file = f.trim_end().into();
        } else if let Some(f) = l.strip_prefix("diff --git ") {
            (file, line) = (f.split_once(" b/").map_or(f, |f| f.1).into(), 1);
        } else if let Some(h) = l.strip_prefix("@@ ") {
            let mut parts = h.split(' ').map(number);
            let (old, new) = (parts.next().unwrap_or((1, 0)), parts.next().unwrap_or((1, 0)));
            (line, left) = (new.0, (old.1, new.1));
        }
        (file.clone(), line, false)
    }).collect()
}

fn line_of(text: &str, at: usize) -> usize {
    text.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() + 1
}

/// Where the words of a quote are on the page, and of several places the one nearest to a line.
/// The page is without its blanks, since one program breaks lines where the other does not.
fn locate(text: &str, page: &[(char, usize)], quote: &str, line: usize) -> Option<(usize, usize)> {
    // A picture has no letters of its own.
    if quote.starts_with("![") {
        return text.match_indices(quote).map(|m| (m.0, m.0 + quote.len())).min_by_key(|p| line_of(text, p.0).abs_diff(line));
    }
    let words: Vec<char> = quote.chars().filter(|c| !c.is_whitespace()).collect();
    if words.is_empty() {
        return None;
    }
    let found = page.windows(words.len()).filter(|w| w[0].0 == words[0] && w.iter().map(|c| c.0).eq(words.iter().copied()));
    found.map(|w| (w[0].1, w[w.len() - 1].1 + w[w.len() - 1].0.len_utf8())).min_by_key(|p| line_of(text, p.0).abs_diff(line))
}

/// The words in a part of the page, as one reads them.
fn quote(text: &str, page: &[(char, usize)], from: usize, to: usize) -> String {
    let at = |to: usize| page.partition_point(|c| c.1 < to);
    let s: String = page[at(from)..at(to).max(at(from))].iter().map(|c| c.0).collect();
    let raw = text.get(from..to).unwrap_or("").trim();
    if s.trim().is_empty() && raw.starts_with("![") { raw } else { s.trim() }.to_string()
}

impl Comments {
    pub fn new(page: &Path, file: Option<PathBuf>, text: &str) -> Comments {
        let page = std::path::absolute(page).unwrap_or(page.into());
        let l = language(&page);
        let mut c = Comments { code: l.is_some(), diff: matches!(l.as_deref(), Some("diff" | "patch")), named: file.is_some(), file: file.unwrap_or(page.with_extension("notes.txt")), page, text: text.into(), ..Comments::default() };
        c.refresh();
        c
    }

    /// What is in the file, nothing if it is not there yet, and an error if it is there and is not ours to write over.
    fn read(&self) -> Result<String, String> {
        // A page may come from a stranger, and what lies beside it could lead to any file.
        if !self.named && std::fs::symlink_metadata(&self.file).is_ok_and(|m| !m.is_file()) {
            return Err(format!("{} is a link or no file", self.file.file_name().unwrap_or_default().to_string_lossy()));
        }
        match std::fs::read_to_string(&self.file) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
            read => read.map_err(|e| e.to_string()),
        }
    }

    /// Read the file again if somebody else has written it. Says whether that was so.
    pub fn refresh(&mut self) -> bool {
        let now = self.read().unwrap_or_default();
        if now == self.known {
            return false;
        }
        let mut old = std::mem::take(&mut self.all);
        self.rest.clear();
        // Each with its line, and whether it has its place.
        let mut found: Vec<(usize, bool, Comment)> = vec![];
        let mut lines = now.lines().peekable();
        while let Some(head) = lines.next() {
            let mut more = vec![];
            while let Some(l) = lines.next_if(|l| l.starts_with("    ") || l.trim().is_empty() && !l.is_empty()) {
                more.push(l.strip_prefix("    ").unwrap_or(""));
            }
            match self.head(head) {
                Some((line, first)) => {
                    let said = more.iter().rposition(|l| !l.starts_with('>')).map_or(0, |i| i + 1);
                    let about: Vec<&str> = more[said..].iter().map(|l| l[1..].strip_prefix(' ').unwrap_or(&l[1..])).collect();
                    let says = std::iter::once(first).chain(more[..said].iter().copied()).collect::<Vec<_>>().join("\n");
                    let quote = about.join("\n");
                    found.push((line, false, Comment { says, quote, ..Comment::default() }));
                }
                None => {
                    self.rest += &format!("{head}\n");
                    more.iter().for_each(|l| self.rest += &format!("    {l}\n"));
                }
            }
        }
        // One that we know keeps its place, since its words on the page may be others by now than in the file. First those that say
        // the same, then those with an answer behind that.
        for answered in [false, true] {
            for (line, placed, c) in found.iter_mut().filter(|f| !f.1) {
                let says = c.says.trim();
                let same = |o: &Comment| o.quote == c.quote && if answered { says.starts_with(o.says.trim()) } else { says == o.says.trim() };
                let near = (0..old.len()).filter(|i| same(&old[*i])).min_by_key(|i| line_of(&self.text, old[*i].from).abs_diff(*line));
                if let Some(i) = near {
                    let o = old.remove(i);
                    (c.from, c.to, *placed) = (o.from, o.to, true);
                }
            }
        }
        for (line, _, c) in found.iter_mut().filter(|f| !f.1) {
            if c.quote == WHOLE {
                *c = Comment { says: std::mem::take(&mut c.says), ..Comment::whole(&self.text) };
                continue;
            }
            let gone = || {
                let at = self.text.split_inclusive('\n').take(line.saturating_sub(1)).map(str::len).sum();
                (at, at)
            };
            (c.from, c.to) = locate(&self.text, &self.letters().1, &c.quote, *line).unwrap_or_else(gone);
        }
        self.all = found.into_iter().map(|f| f.2).collect();
        self.known = now;
        // The file has the one that is being typed too, where the one stood that it changes.
        if let Some(i) = self.draft.as_ref().and_then(|d| self.all.iter().position(|c| c.is(d))) {
            self.all.remove(i);
            self.all.extend(self.was.clone());
        }
        self.sort();
        true
    }

    /// The line and the first words of a comment, if it is about this page.
    fn head<'a>(&self, head: &'a str) -> Option<(usize, &'a str)> {
        let (colon, line, says) = head.match_indices(':').find_map(|(i, _)| {
            let (n, says) = head[i + 1..].split_once(": ")?;
            Some((i, n.parse().ok()?, says))
        })?;
        if self.diff {
            return places(&self.text).iter().position(|p| p.0 == head[..colon] && p.1 == line).map(|i| (i + 1, says));
        }
        self.page.ends_with(&head[..colon]).then_some((line, says))
    }

    fn letters(&self) -> &Letters {
        self.page_letters.get_or_init(|| seen(&self.text, self.code))
    }

    fn sort(&mut self) {
        self.all.sort_by_key(|c| (c.from, c.to));
    }

    /// Write them all down, each with the line and the words that it has by now.
    pub fn write(&mut self) -> Result<(), String> {
        let name = std::env::current_dir().ok().and_then(|d| self.page.strip_prefix(d).ok()).unwrap_or(&self.page).display().to_string();
        let places = if self.diff { places(&self.text) } else { vec![] };
        let mut out = self.rest.clone();
        let was = self.was.as_ref().filter(|_| self.draft.is_some());
        let gives_way = was.and_then(|w| self.all.iter().position(|c| c.is(w)));
        for (_, c) in self.all.iter_mut().chain(&mut self.draft).enumerate().filter(|(i, _)| Some(*i) != gives_way) {
            if c.to > c.from {
                c.quote = quote(&self.text, &self.page_letters.get_or_init(|| seen(&self.text, self.code)).0, c.from, c.to);
            }
            let line = line_of(&self.text, c.from);
            let (name, line) = places.get(line - 1).map_or((&name, line), |p| (&p.0, p.1));
            out += &format!("{name}:{line}: {}\n    > {}\n", c.says.trim().replace('\n', "\n    "), c.quote.replace('\n', "\n    > "));
        }
        if out == self.known {
            return Ok(());
        }
        self.read().map_err(|e| format!("cannot keep the comment: {e}"))?;
        if out.is_empty() && !self.named { std::fs::remove_file(&self.file) } else { crate::disk::put(&self.file, out.as_bytes(), false) }.map_err(|e| format!("cannot keep the comment: {e}"))?;
        self.known = out;
        Ok(())
    }

    /// Write down what is being typed, in place of the one that it changes, or that nothing is.
    pub fn draft(&mut self, draft: Option<Comment>, was: Option<&Comment>) -> Result<(), String> {
        if draft.is_none() && self.draft.is_none() {
            return Ok(());
        }
        // Somebody else may have written since.
        self.refresh();
        (self.draft, self.was) = (draft, was.cloned());
        self.write()
    }

    /// Where the one is that is being typed. From and to are the same if its words are gone from the page.
    pub fn drafted(&self) -> Option<(usize, usize)> {
        self.draft.as_ref().map(|d| (d.from, d.to))
    }

    /// Keep a comment in place of another one, or as a new one. Without words it is taken away.
    pub fn keep(&mut self, was: Option<&Comment>, mut new: Comment) -> Result<(), String> {
        self.refresh();
        (self.draft, self.was) = (None, None);
        let at = was.and_then(|w| self.all.iter().position(|c| c.is(w)));
        if let Some(i) = at {
            self.all.remove(i);
        }
        if !new.says.trim().is_empty() {
            if new.to > new.from {
                new.quote = quote(&self.text, &self.letters().0, new.from, new.to);
            }
            // One that is changed keeps its place among those on the same words.
            self.all.insert(at.unwrap_or(self.all.len()), new);
            self.sort();
        }
        self.write()
    }

    /// Whether there is something to comment on.
    pub fn words(&self, from: usize, to: usize) -> String {
        quote(&self.text, &self.letters().0, from, to)
    }

    /// The page has another text now: every place moves with what it stands on.
    pub fn follow(&mut self, text: &str) {
        if text == self.text {
            return;
        }
        let (old, new) = (self.text.as_bytes(), text.as_bytes());
        let same = old.iter().zip(new).take_while(|(a, b)| a == b).count();
        let most = old.len().min(new.len()) - same;
        let tail = old.iter().rev().zip(new.iter().rev()).take(most).take_while(|(a, b)| a == b).count();
        let (mut a, mut end, mut now) = (same, old.len() - tail, new.len() - tail);
        while !text.is_char_boundary(a) || !self.text.is_char_boundary(a) {
            a -= 1;
        }
        while !self.text.is_char_boundary(end) || !text.is_char_boundary(now) {
            (end, now) = (end + 1, now + 1);
        }
        // A line put in before one that begins as it does is a line of its own, and not the middle of that one.
        let begins = text[..now].rfind('\n').map_or(0, |i| i + 1);
        let back = now - begins;
        if end == a && back <= a && begins > a - back && old[a - back..a] == new[begins..now] && (a == back || old[a - back - 1] == b'\n') {
            (a, end, now) = (a - back, end - back, begins);
        }
        self.text = text.into();
        self.page_letters.take();
        for c in self.all.iter_mut().chain(&mut self.draft) {
            if c.quote == WHOLE {
                *c = Comment { says: std::mem::take(&mut c.says), ..Comment::whole(text) };
                continue;
            }
            let gone = c.from == c.to;
            c.from = if c.from >= end { c.from - end + now } else if c.from <= a { c.from } else { now };
            c.to = if c.to <= a { c.to } else if c.to >= end { c.to - end + now } else { a };
            if gone || c.to <= c.from {
                // Its text went. After an undo, or put in elsewhere, it is there again.
                c.from = c.from.min(text.len());
                c.to = c.from;
                if let Some((from, to)) = locate(text, &self.page_letters.get_or_init(|| seen(text, self.code)).1, &c.quote, line_of(text, c.from)) {
                    (c.from, c.to) = (from, to);
                }
            }
        }
        self.sort();
    }

    /// The one after a place, or before it, and round at the end.
    pub fn next(&self, from: usize, chosen: Option<usize>, on: bool) -> Option<usize> {
        let n = self.all.len();
        if n == 0 {
            return None;
        }
        Some(match (chosen, on) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => self.all.iter().position(|c| c.from > from).unwrap_or(0),
            (None, false) => self.all.iter().rposition(|c| c.from < from).unwrap_or(n - 1),
        })
    }
}
