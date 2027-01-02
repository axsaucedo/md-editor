// The front matter as a small table, as the preview of VS Code has it: a key, and what it says. Only to be looked at:
// the cursor is never in it, and the file's own lines stand there once somebody goes into them to edit.
use super::*;

/// What stands between the items of a list, since an item can have a comma in it.
const BETWEEN: &str = " · ";

/// Each key with its lines, and whether those are settings of their own, which stay as they are written.
fn settings(front: &str) -> Vec<(&str, Vec<String>, bool)> {
    let mut all: Vec<(&str, &str, Vec<&str>)> = vec![];
    for l in front.lines().skip(1).map(str::trim_end).take_while(|l| !matches!(*l, "---" | "...")) {
        match l.split_once(':').filter(|_| !l.starts_with([' ', '\t', '#', '-'])) {
            Some((key, says)) => all.push((key, says.trim(), vec![])),
            None if l.starts_with('#') => {}
            None => all.last_mut().into_iter().for_each(|a| a.2.push(l)),
        }
    }
    all.into_iter().map(|(key, says, below)| {
        let (lines, nested) = value(says, &below);
        (key, lines, nested)
    }).collect()
}

/// What a key says, in the forms that pages use. What is none of them is shown as it is written, so nothing is lost.
fn value(says: &str, below: &[&str]) -> (Vec<String>, bool) {
    let least = below.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start_matches([' ', '\t']).len()).min().unwrap_or(0);
    let mut below: Vec<&str> = below.iter().map(|l| l.get(least..).unwrap_or("")).collect();
    while below.last().is_some_and(|l| l.is_empty()) {
        below.pop();
    }
    let block = says.starts_with(['|', '>']) && says[1..].chars().all(|c| "+-0123456789".contains(c));
    if block && says.starts_with('|') {
        return (below.iter().map(|l| l.to_string()).collect(), false);
    }
    if block {
        return (below.split(|l| l.is_empty()).map(|p| p.join(" ")).filter(|p| !p.is_empty()).collect(), false);
    }
    // Only a remark, or a name or a kind for what stands below.
    let says = if says.starts_with('#') && !below.is_empty() { "" } else { says };
    if says.starts_with(['&', '!']) && !says.contains(' ') && !below.is_empty() {
        return ([&[says], &below[..]].concat().iter().map(|l| l.to_string()).collect(), true);
    }
    if !says.is_empty() {
        let all = [&[says], &below[..]].concat().iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
        let list = all.strip_prefix('[').and_then(|l| l.strip_suffix(']')).filter(|l| !l.contains(['[', '{']));
        return (vec![list.map_or_else(|| plain(&all), |l| parts(l).join(BETWEEN))], false);
    }
    let items: Option<Vec<String>> = below.iter().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| {
        let item = l.strip_prefix("- ")?.trim();
        let more = !item.starts_with(['"', '\'']) && (item.contains(": ") || item.ends_with(':')) || item.starts_with(['-', '|', '>']);
        (!more).then(|| plain(item))
    }).collect();
    match items {
        Some(items) => (vec![items.join(BETWEEN)], false),
        None => (below.iter().map(|l| l.to_string()).collect(), true),
    }
}

/// The words without the quotes around them.
fn plain(s: &str) -> String {
    let inner = |q: char| s.strip_prefix(q).and_then(|s| s.strip_suffix(q));
    match (inner('"'), inner('\'')) {
        (Some(s), _) => s.replace("\\\"", "\"").replace("\\\\", "\\"),
        (_, Some(s)) => s.replace("''", "'"),
        _ => s.into(),
    }
}

/// A list in one line, at the commas that stand in no quotes.
fn parts(s: &str) -> Vec<String> {
    let mut quote = None;
    let cut = s.split(|c: char| {
        match quote {
            Some(q) if c == q => quote = None,
            None if matches!(c, '"' | '\'') => quote = Some(c),
            _ => {}
        }
        c == ',' && quote.is_none()
    });
    cut.map(|p| plain(p.trim())).filter(|p| !p.is_empty()).collect()
}

impl Page {
    /// As wide as its words, and a value goes on in its column. What it says is told too, for whoever copies the page.
    pub(super) fn lay_front(&mut self, s: &str, l: &Leaf, right: f64, out: &mut Laid) {
        let (u, all) = (self.u, settings(&s[l.from..l.to]));
        let (high, size, pad, over) = (19.0 * u, 13.0 * u, 11.0 * u, 5.0 * u);
        let wide = |p: &Piece| p.xs.last().unwrap_or(&p.x) - p.x;
        let room = right - l.x - 4.0 * pad;
        let (bold, plain) = (Style { bold: true, ink: Some(DIM), ..Style::default() }, Style { ink: Some(INK), ..Style::default() });
        let column = |page: &mut Page, text: &str, st: Style, width: f64, x: f64, y: f64| -> (f64, Vec<Piece>) {
            let text: Vec<Letter> = text.chars().map(|c| (if c == '\t' { ' ' } else { c }, 0, st)).collect();
            let mut pieces = page.measure(&text, size, width, false, x, y, high);
            pieces.iter_mut().enumerate().for_each(|(i, p)| p.base += i as f64 * high);
            (pieces.iter().map(wide).fold(0.0, f64::max), pieces)
        };
        let first = all.iter().map(|a| column(self, a.0, bold, 1e6, 0.0, 0.0).0).fold(0.0, f64::max).min(room * 0.4) + u;
        let (x, mut y, mut most) = (l.x + first + 3.0 * pad, 0.0, 0.0f64);
        let mut lines = vec![];
        for (key, says, nested) in &all {
            if y > 0.0 {
                lines.push(y);
            }
            let (_, keys) = column(self, key, bold, first, l.x + pad, y + over);
            out.told.push((l.x, y + over + high / 2.0, format!("{key}:")));
            let mut rows = keys.len().max(1);
            out.words.extend(keys);
            let mut n = 0;
            for line in says {
                let at = y + over + n as f64 * high;
                let (w, pieces) = column(self, line, Style { code: *nested, ..plain }, room - first, x, at);
                out.told.push((x, at + high / 2.0, line.clone()));
                most = most.max(w);
                n += pieces.len().max(1);
                out.words.extend(pieces);
            }
            rows = rows.max(n);
            y += rows as f64 * high + 2.0 * over;
        }
        let w = first + most + 4.0 * pad;
        out.ground.push(Deco::Fill(Rect { x: l.x, y: 0.0, w: first + 2.0 * pad, h: y }, (23, 17, 40), 7.0 * u));
        out.ground.extend(lines.iter().map(|at| Deco::Fill(Rect { x: l.x, y: *at, w, h: u }, LINE, 0.0)));
        out.ground.push(Deco::Fill(Rect { x: l.x + first + 2.0 * pad, y: 0.0, w: u, h: y }, LINE, 0.0));
        out.ground.push(Deco::Frame(Rect { x: l.x, y: 0.0, w, h: y }, LINE, 7.0 * u));
        // By this row without height the cursor goes into it from below.
        out.rows.push(Row { y, h: 0.0, x: l.x, from: line_start(s, l.to) - l.from, to: l.to - l.from, pieces: vec![], margin: 0 });
        out.height = y + 9.0 * u;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_key_says_in_each_form() {
        let page = "---\ntitle: \"One: \\\"two\\\"\"\nurl: https://a.b/c\n# a remark\nempty:\ntags:\n  - sea\n  - 'it''s'\nflat:\n- a\n- \"b: c\"\nlist: [x, \"y, z\"]\nlong: >-\n  one\n  two\n\n  three\nkept: |\n  a\n    b\nwrapped: some\n  words\nown:\n  from: 1\n  # why\n  to:\n    - 2\n---";
        let all: Vec<(&str, String, bool)> = settings(page).into_iter().map(|(k, v, n)| (k, v.join("|"), n)).collect();
        let want = [("title", "One: \"two\"", false), ("url", "https://a.b/c", false), ("empty", "", false), ("tags", "sea · it's", false), ("flat", "a · b: c", false), ("list", "x · y, z", false), ("long", "one two|three", false), ("kept", "a|  b", false), ("wrapped", "some words", false), ("own", "from: 1|# why|to:|  - 2", true)];
        assert_eq!(all, want.map(|(k, v, n)| (k, v.to_string(), n)));
    }

    #[test]
    fn what_stands_behind_a_key_with_lines_below() {
        let all: Vec<(Vec<String>, bool)> = settings("---\ntags: # where\n  - sea\n  - sand\nown: &o\n  a: 1\n  b: 2\nwide:\n \u{3000}kept: 1\n  b: 2\n---").into_iter().map(|a| (a.1, a.2)).collect();
        let lines = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(all, [(lines(&["sea · sand"]), false), (lines(&["&o", "a: 1", "b: 2"]), true), (lines(&["\u{3000}kept: 1", " b: 2"]), true)]);
    }

    /// Nothing that a page may have there ends the program.
    #[test]
    fn odd_ones_are_shown_too() {
        for odd in ["---\na:\n\u{3000}b\n  c\n---", "---\na: |é\n---", "---\na: [\n---", "---\na: \"\n---", "---\na: '\n---", "---\r\na: 1\r\n---\r", "---\na:\n-\n- \n---"] {
            assert_eq!(settings(odd).len(), 1, "{odd:?}");
        }
    }
}
