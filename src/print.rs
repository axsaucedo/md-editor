// The page into the output, as cat would: pictures that scroll away with the rest, and then we are gone. So what a
// picture shows goes with it and not in a file. The terminal draws it on its own ground. A multiplexer that keeps
// text for copying is told what each row says; a terminal ignores that.
use crate::code::Lines;
use crate::page::{Eye, Over, Page, Rgb, lead};
use crate::term::{ROWS, Size, b64, place_each};
use std::io::Write;

/// How much is printed if nobody asks for all: some screens. The terminal keeps the pictures as long as one can scroll to them.
const MOST: usize = 240;
/// Wider than this is hard to read, and in half of the window it would have no room.
const WIDEST: usize = 100;

/// The page as pictures.
pub fn pictures(page: &mut Page, text: &str, size: Size, all: bool) -> Result<(), String> {
    let size = Size { cols: size.cols.min(WIDEST), ..size };
    let (wide, high) = (size.cols * size.cell.0, ROWS * size.cell.1);
    page.printed = true;
    page.show(text, Eye { cursor: 0, insert: false, reads: true, shut: true }, &[]);
    let rows = (page.height / size.cell.1 as f64).ceil() as usize;
    let words = page.words(text, size.cell.1 as f64, rows);
    let shown = if all || rows <= MOST + ROWS { rows } else { MOST };
    // Not the numbers of the page printed before, which is still in view. Never 80 as the first byte, or what ph takes for its own.
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_micros() as u32) ^ std::process::id() << 10;
    let mut out = std::io::stdout().lock();
    for n in 0..shown.div_ceil(ROWS) {
        let id = 0x10_0000 | (seed.wrapping_add(n as u32) & 0xf_ffff);
        let here = ROWS.min(shown - n * ROWS);
        let top = (n * high) as f64;
        let data = b64(crate::png(page.strip(top, high, &Over::default()), wide, high).ok_or("cannot make a picture")?);
        let mut s = String::new();
        let mut head = format!("a=T,U=1,f=100,i={id},c={},r={ROWS},q=2,", size.cols);
        let mut rest = data.as_str();
        while !rest.is_empty() {
            let (part, next) = rest.split_at(rest.len().min(4096)); // the most the protocol takes at once
            s += &format!("\x1b_G{head}m={};{part}\x1b\\", !next.is_empty() as u8);
            (head, rest) = (String::new(), next);
        }
        // A command longer than 4 KB may not come through: rather nothing than half.
        let words = b64(words[n * ROWS..n * ROWS + here].join("\n"));
        if words.len() <= 4096 {
            s += &format!("\x1b_ph;{id};{words}\x1b\\");
        }
        for r in 0..here {
            s += &format!("{}\x1b[39m\n", place_each(id, r, size.cols));
        }
        out.write_all(s.as_bytes()).map_err(|e| e.to_string())?;
    }
    if shown < rows {
        let _ = writeln!(out, "\x1b[2m{} more rows, --print --all has them all\x1b[0m", rows - shown);
    }
    out.flush().map_err(|e| e.to_string())
}

/// Where no pictures show: the file as it is written, with some colour.
pub fn text(doc: &str, code: Option<&str>) {
    let paint = |c: Rgb, s: &str| format!("\x1b[38;2;{};{};{}m{s}\x1b[39m", c.0, c.1, c.2);
    let mut lines = code.map(|l| Lines::new(l, lead()[0]));
    let mut out = std::io::stdout().lock();
    for l in doc.lines() {
        // What stands in a page never reaches the terminal as a command.
        let l = &l.chars().filter(|c| !c.is_control() || *c == '\t').collect::<String>();
        let fence = l.trim_start().strip_prefix("```").filter(|_| code.is_none());
        let line = match (&mut lines, fence) {
            (now, Some(language)) => {
                *now = if now.is_some() { None } else { Some(Lines::new(language, lead()[0])) };
                paint((143, 138, 163), l)
            }
            (Some(c), None) => c.next(l).iter().map(|(t, c)| c.map_or(t.clone(), |c| paint(c, t))).collect(),
            (None, None) if l.starts_with('#') => format!("\x1b[1m{}\x1b[22m", paint(lead()[0], l)),
            _ => l.into(),
        };
        if writeln!(out, "{line}").is_err() {
            return; // whoever read it has gone
        }
    }
}
