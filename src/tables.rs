// A table is typed in as it is drawn. The cursor is always in a cell, and nothing that one types or deletes
// reaches the signs between the cells. In the file only the words of that cell change.
use crate::app::App;
use crate::lists::blanks;
use rustvim_engine::Key;

/// A cell in a line, as bytes: from behind the sign before it up to the next one, and its words in there.
pub struct Cell {
    pub from: usize,
    pub to: usize,
    pub a: usize,
    pub b: usize,
}

/// How much of a line stands before a row, for one in a quote or a list.
fn before(line: &str) -> usize {
    // The first dash under a head is no item of a list.
    if line.chars().all(|c| "|-:> \t".contains(c)) {
        return line.len() - line.trim_start_matches(['>', ' ', '\t']).len();
    }
    crate::lists::lead(line).map_or(0, |l| l.words)
}

pub fn cells(line: &str) -> Vec<Cell> {
    let mut from = before(line);
    from += blanks(&line[from..]);
    from += line[from..].starts_with('|') as usize;
    let mut out = vec![];
    while from < line.len() {
        let to = (from..line.len()).find(|i| line.as_bytes()[*i] == b'|' && (*i == 0 || line.as_bytes()[i - 1] != b'\\')).unwrap_or(line.len());
        let text = &line[from..to];
        // In an empty one the words begin behind the first of two blanks.
        let a = if text.trim().is_empty() { from + (text.len() > 1) as usize } else { from + blanks(text) };
        if to < line.len() || !text.trim().is_empty() {
            out.push(Cell { from, to, a, b: a.max(from + text.trim_end().len()) });
        }
        from = to + 1;
    }
    out
}

impl App {
    /// The first line of the table that a line is a row of. The line of dashes is none.
    fn table(&mut self, n: usize) -> Option<usize> {
        // What stands under a table is a row of it too, with or without the signs, down to the next empty line.
        let near = |n: &usize| !self.line(*n).trim().is_empty();
        if n > self.ed.lines().len() || !self.line(n).contains('|') && !(1..n).rev().take_while(near).any(|n| self.line(n).contains('|')) {
            return None;
        }
        self.show();
        let from = self.page.table(self.offset(n, 0))?;
        let first = self.ed.text()[..from].matches('\n').count() + 1;
        (n != first + 1).then_some(first)
    }

    /// The cell that the cursor is in, or the one that is nearest, with all of its row.
    fn cell(&mut self) -> Option<(usize, Vec<Cell>)> {
        let (n, b) = self.at();
        let first = self.table(n)?;
        // What is behind the last column is not drawn.
        let mut row = cells(self.line(n));
        row.truncate(cells(self.line(first + 1)).len());
        let i = row.iter().position(|c| b <= c.to).unwrap_or(row.len().checked_sub(1)?);
        Some((i, row))
    }

    fn go_to_cell(&mut self, n: usize, byte: usize) {
        self.go(self.offset(n, byte));
    }

    /// While one types, the cursor is in a cell.
    pub fn stay_in_cell(&mut self) {
        let (n, b) = self.at();
        if self.insert() && let Some((i, row)) = self.cell() {
            let c = &row[i];
            if b < c.a || b > c.to {
                self.go_to_cell(n, if b < c.a { c.a } else { c.b });
            }
        }
    }

    /// Type a row with nothing in it, where a line has just begun, and go into its first cell.
    fn empty_row(&mut self, first: usize) {
        let dashes = self.line(first + 1).to_string();
        let start = dashes[..dashes.len() - dashes.trim_start_matches([' ', '\t', '>']).len()].to_string();
        self.begin(&(start.clone() + "|" + &"  |".repeat(cells(&dashes).len())));
        self.go_to_cell(self.at().0, start.len() + 2);
    }

    /// A new row under a line, or under the head and its dashes.
    fn row_below(&mut self, first: usize) {
        let n = self.at().0.max(first + 1);
        self.go_to_cell(n, self.line(n).len());
        self.ed.key(Key::End);
        self.ed.key(Key::Enter);
        self.empty_row(first);
    }

    fn next_cell(&mut self, i: usize, row: &[Cell]) {
        let (n, first) = (self.at().0, self.table(self.at().0).unwrap_or(1));
        if let Some(c) = row.get(i + 1) {
            return self.go_to_cell(n, c.b);
        }
        if row.len() < cells(self.line(first + 1)).len() {
            // The row has fewer than the head: here is one more.
            let line = self.line(n);
            let (end, closed) = (line.len(), line.trim_end().ends_with('|'));
            self.go_to_cell(n, end);
            self.ed.key(Key::End);
            self.type_text(if closed { "  |" } else { " |  |" });
            return self.go_to_cell(n, self.line(n).len() - 2);
        }
        let to = if n == first { n + 2 } else { n + 1 };
        match self.table(to) {
            Some(f) if f == first => {
                let at = cells(self.line(to)).first().map_or(0, |c| c.b);
                self.go_to_cell(to, at);
            }
            _ => self.row_below(first),
        }
    }

    /// A key while one types in a table. Says whether it did something.
    pub fn type_in_table(&mut self, k: &str) -> bool {
        let (n, b) = self.at();
        if k == "\r" && b == self.line(n).len() && n > 1 && let Some(first) = self.table(n - 1) && first == n - 1 {
            // Behind the dashes the first row begins.
            self.row_below(first);
            return true;
        }
        let Some((i, row)) = self.cell() else { return false };
        let c = &row[i];
        let first = self.table(n).unwrap_or(n);
        match k {
            "\t" => self.next_cell(i, &row),
            "\x1b[Z" if i > 0 => self.go_to_cell(n, row[i - 1].b),
            "\x1b[Z" if n > first => {
                let to = if n == first + 2 { first } else { n - 1 };
                let at = cells(self.line(to)).last().map_or(0, |c| c.b);
                self.go_to_cell(to, at);
            }
            "\x1b[Z" => {}
            // As one writes a table by hand: the next cell. Behind a backslash it is a letter.
            "|" if self.line(n)[..b].ends_with('\\') => return false,
            "\x1b[A" | "\x1b[B" => {
                let on = k == "\x1b[B";
                let to = if on { n + 1 + (n == first) as usize } else { n.saturating_sub(1 + (n == first + 2) as usize) };
                if to == 0 || self.table(to) != Some(first) {
                    if on && n == first {
                        // Only a head and its dashes.
                        self.go_to_cell(to.min(self.ed.lines().len()), 0);
                    }
                    return on && n == first;
                }
                let next = cells(self.line(to));
                let at = next.get(i).or(next.last()).map_or(0, |c| c.b);
                self.go_to_cell(to, at);
            }
            " " if c.a == c.b => {}
            "|" => {
                if b > c.b {
                    self.back_to(c.b);
                }
                if c.b > c.a && i + 1 < row.len() {
                    self.next_cell(i, &cells(self.line(n)));
                }
            }
            "\r" if n > first && row.iter().all(|c| c.a == c.b) && self.table(n + 1) != Some(first) => {
                // Nothing was written here, so the table ends, with an empty line: what is right under it is a row.
                self.go_to_cell(n, self.line(n).len());
                self.ed.key(Key::End);
                self.back_to(0);
                self.ed.key(Key::Enter);
            }
            "\r" => self.row_below(first),
            "\x7f" | "\x17" | "\x1b\x7f" if b <= c.a || c.a == c.b => {}
            // For Vim a sign right behind the | is one word with it.
            "\x17" | "\x1b\x7f" if self.line(n)[c.a..b].trim_end().chars().all(|c| c.is_ascii_punctuation() && c != '_') => self.back_to(c.a),
            "\x15" => self.back_to(c.a),
            "\x1b[3~" if b >= c.b => {}
            "\x1b[C" if b >= c.b => {
                if i + 1 < row.len() {
                    self.go_to_cell(n, row[i + 1].a);
                }
            }
            "\x1b[D" if b <= c.a => {
                if i > 0 {
                    self.go_to_cell(n, row[i - 1].b);
                }
            }
            "\x1b[H" => self.go_to_cell(n, c.a),
            "\x1b[F" => self.go_to_cell(n, c.b),
            _ => return false,
        }
        true
    }

    /// o, O, A, I, C, D and x in a table. Says whether it did something.
    pub fn change_table(&mut self, k: &str) -> bool {
        let (n, b) = self.at();
        let Some((i, row)) = self.cell() else { return false };
        let first = self.table(n).unwrap_or(n);
        let c = &row[i];
        match k {
            "o" | "O" => {
                if k == "O" && n == first {
                    return false;
                }
                if n == first {
                    self.ed.key(Key::Char('j'));
                }
                self.type_text(k);
                self.empty_row(first);
            }
            // The end and the beginning of the cell, as they are those of the line elsewhere.
            "A" if c.b > c.a => {
                let last = self.line(n)[..c.b].char_indices().next_back().map_or(c.a, |l| l.0);
                self.go_to_cell(n, last);
                self.type_text("a");
            }
            "A" | "I" => {
                self.go_to_cell(n, c.a);
                self.type_text("i");
            }
            "D" | "x" if b >= c.b => {}
            "x" => return false,
            "C" if b >= c.b => self.type_text("i"),
            // To the end of the cell, as it is to the end of the line elsewhere.
            _ => {
                let letters = self.line(n)[b..c.b].chars().count();
                self.type_text(&format!("{}{letters}l", k.to_lowercase()));
            }
        }
        true
    }

    /// What is pasted into a cell stays in it. Rows of a table are put in as they are.
    pub fn for_cell(&mut self, text: &str) -> Option<String> {
        if text.trim_start().starts_with('|') || self.cell().is_none() {
            return None;
        }
        Some(text.trim_end().replace("\r\n", " ").replace(['\n', '\r'], " ").replace("\\|", "|").replace('|', "\\|"))
    }
}
