// The terminal: the page as pictures of a few rows each, of which only those go out that have changed.
use crate::app::App;
use crate::page::Page;
use crate::term::{self, In, ROWS, Tty};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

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

pub fn run(file: PathBuf, text: String, notes: Option<PathBuf>) -> Result<(), String> {
    let mut tty = Tty::open().map_err(|e| format!("no terminal: {e}"))?;
    let (size, shows) = tty.ask();
    if !shows {
        return Err("this terminal shows no pictures. Try it in Ghostty, or in ph inside Ghostty.".into());
    }
    for s in [libc::SIGWINCH, libc::SIGHUP, libc::SIGTERM] {
        // SAFETY: the handler only sets a flag.
        unsafe { libc::signal(s, on_signal as *const () as libc::sighandler_t) };
    }
    let tmp = std::env::temp_dir().join(format!("md-editor-{}", std::process::id()));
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
