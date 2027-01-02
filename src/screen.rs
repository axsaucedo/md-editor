// The terminal: the page as pictures of a few rows each, of which only those go out that have changed.
use crate::app::{App, With};
use crate::disk::{Disk, Guard};
use crate::page::straight;
use crate::term::{self, In, ROWS, Tty};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant};

static RESIZED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(s: libc::c_int) {
    if s == libc::SIGWINCH {
        return RESIZED.store(true, Relaxed);
    }
    STOP.store(true, Relaxed);
    // If it does not come to look at that, it ends all the same. SAFETY: allowed in a signal handler.
    unsafe { libc::alarm(10) };
}

struct Screen {
    tty: Tty,
    /// The pictures that are in the terminal: which strip, what it shows, its number.
    strips: HashMap<i64, (u64, u32)>,
    next: u32,
    tmp: Folder,
    old: Vec<(Instant, PathBuf)>,
}

/// Where the pictures lie for the terminal, some MB each. It goes with the one that holds it, so also if we fall over.
struct Folder(PathBuf);

/// The folders of those that were killed, which nobody could remove: ours by name, with nothing but pictures in them, and no
/// process has that number any more.
fn sweep(all: &std::path::Path) {
    for e in std::fs::read_dir(all).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.strip_prefix("phantom-markdown-").and_then(|n| n.parse::<i32>().ok()).filter(|n| *n > 0) else { continue };
        // SAFETY: signal 0 only asks whether there is such a process.
        let gone = unsafe { libc::kill(pid, 0) } < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
        let picture = |f: std::io::Result<std::fs::DirEntry>| f.is_ok_and(|f| f.path().extension().is_some_and(|x| x == "rgba") && f.file_type().is_ok_and(|t| t.is_file()));
        if gone && e.file_type().is_ok_and(|t| t.is_dir()) && std::fs::read_dir(e.path()).is_ok_and(|mut d| d.all(picture)) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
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
            let file = self.tmp.0.join(format!("{id}.rgba"));
            let _ = std::fs::write(&file, straight(a.page.strip(top, high, &over)));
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
        for y in 0..a.shown() {
            let (n, r) = ((a.top + y).div_euclid(ROWS as i64), (a.top + y).rem_euclid(ROWS as i64));
            let place = term::place(self.strips[&n].1, r as usize, a.size.cols);
            // ph looks for what is selected only in rows whose cells are bold. A cell of a picture has no letter that shows it.
            let from = (a.top + y) as f64 * a.size.cell.1 as f64;
            let bold = if a.picked_in(from, from + a.size.cell.1 as f64) { "\x1b[1m" } else { "" };
            s += &format!("\x1b[{};1H\x1b[0m{bold}{place}", y + 1);
        }
        s += &format!("\x1b[{};1H\x1b[0m{foot}\x1b[K\x1b[0m", a.size.rows);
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
        self.old.push((Instant::now(), self.tmp.0.join(format!("{id}.rgba"))));
    }
}

/// The screen as we need it, and as it was before.
const OURS: &str = "\x1b[?1049h\x1b[?25l\x1b[?1002h\x1b[?1006h\x1b[?1016h\x1b[?2004h\x1b[>1u";
const BACK: &str = "\x1b[<u\x1b[?2004l\x1b[?1016l\x1b[?1006l\x1b[?1002l\x1b[?25h\x1b[?1049l";

pub fn run(disk: Disk, text: String, notes: Option<PathBuf>, line: usize, read: bool, fixed: bool, with: With) -> Result<Option<String>, String> {
    let guard = Guard::new().map_err(|e| format!("there is no place to keep words that are not saved: {e}"))?;
    let mut tty = Tty::open().map_err(|e| format!("no terminal: {e}"))?;
    let (size, shows) = tty.ask();
    if !shows {
        return Err("this terminal shows no pictures. Try it in Ghostty, or in ph inside Ghostty.".into());
    }
    for s in [libc::SIGWINCH, libc::SIGHUP, libc::SIGTERM, libc::SIGINT, libc::SIGQUIT] {
        // SAFETY: the handler only sets a flag.
        unsafe { libc::signal(s, on_signal as *const () as libc::sighandler_t) };
    }
    let tmp = std::env::temp_dir().join(format!("phantom-markdown-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let tmp = Folder(tmp);
    // Beside the page, which does not wait for it.
    std::thread::spawn(|| sweep(&std::env::temp_dir()));
    tty.write(OURS);
    // If it falls over, what it says is to be read on the screen as it was before.
    let say = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |why| {
        let _ = std::fs::write("/dev/tty", BACK);
        say(why);
        eprintln!("What you typed is kept: open the page again, and it asks whether you want it.");
    }));
    let mut a = App::new(disk, text, size, notes);
    a.open_to(read, fixed);
    a.with(with);
    a.start(line);
    a.watch(Some(guard));
    a.show();
    let mut s = Screen { tty, strips: HashMap::new(), next: 1, tmp, old: vec![] };
    s.draw(&a);
    // A long page is laid out to its end between the keys.
    let mut looked = Instant::now();
    while !a.quit && !STOP.load(Relaxed) && s.tty.wait(if a.page.whole { a.moves().map_or(500, |t| t.as_millis().min(499) as i32 + 1) } else { 0 }) {
        if RESIZED.swap(false, Relaxed) {
            let (size, _) = s.tty.ask();
            a.resize(size);
            let mut after = String::new();
            for (_, (_, id)) in std::mem::take(&mut s.strips) {
                s.forget(id, &mut after);
            }
            s.tty.write(&after);
            s.draw(&a);
        }
        let events = s.tty.events();
        if events.is_empty() {
            // An agent may have written the page, or answered a comment.
            let due = !a.page.whole || looked.elapsed() >= Duration::from_millis(450);
            if due {
                looked = Instant::now();
            }
            if due && a.idle() {
                a.show();
                s.draw(&a);
            } else if a.moves().is_some() {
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
        a.keep();
        if let Some(words) = a.copies.take() {
            s.tty.write(&format!("\x1b]52;c;{}\x1b\\", term::b64(words)));
        }
        if let Some(command) = a.lends.take() {
            s.tty.write(BACK);
            let done = s.tty.lend(&command);
            s.tty.write(OURS);
            if !done.is_ok_and(|d| d.success()) {
                a.says = format!("this did not work: {command}");
            }
            // The window may have another size by now.
            RESIZED.store(true, Relaxed);
            continue;
        }
        s.draw(&a);
    }
    let mut after = String::new();
    for (_, (_, id)) in std::mem::take(&mut s.strips) {
        s.forget(id, &mut after);
    }
    s.tty.write(&(after + BACK));
    // Whoever started it can tell that nobody closed the page.
    if a.quit { Ok(a.ended) } else { Err("ended from outside, and what was typed is kept".into()) }
}
