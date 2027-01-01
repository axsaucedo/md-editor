// md-editor: the finished page of a Markdown file, edited with Vim's keys.
use md_editor::app::{self, App};
use md_editor::page;
use md_editor::term::{self, ROWS, Size};
use md_editor::{code, disk, lists, png, print, screen};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

/// How many of a thousand pixels look different from those of a picture, or none if it has another size.
fn apart(file: &str, now: &[u8], w: usize, h: usize) -> Option<usize> {
    let space = CGColorSpace::new_device_rgb()?;
    let mut was = vec![0u8; w * h * 4];
    // SAFETY: the context writes into was, which is that large and lives longer.
    unsafe {
        let image = objc2_image_io::CGImageSource::with_data(&CFData::from_bytes(&std::fs::read(file).ok()?), None)?.image_at_index(0, None)?;
        if (CGImage::width(Some(&image)), CGImage::height(Some(&image))) != (w, h) {
            return None;
        }
        let ctx = CGBitmapContextCreate(was.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?;
        CGContext::draw_image(Some(&ctx), CGRect { origin: CGPoint { x: 0.0, y: 0.0 }, size: CGSize { width: w as f64, height: h as f64 } }, Some(&image));
    }
    let far = was.chunks(4).zip(now.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 60)).count();
    Some(far * 1000 / (w * h))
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
                "Home" => "\x1b[H".into(),
                "End" => "\x1b[F".into(),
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

fn printed(file: Option<PathBuf>, all: bool) {
    use std::io::{IsTerminal, Read};
    let fail = |e: String| -> ! {
        eprintln!("{e}");
        std::process::exit(1)
    };
    let text = match &file {
        Some(f) => std::fs::read_to_string(f).unwrap_or_else(|e| fail(format!("{}: {e}", f.display()))),
        None if std::io::stdin().is_terminal() => fail("which file?".into()),
        None => {
            let mut b = vec![];
            let _ = std::io::stdin().read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        }
    };
    // Into a file or another program: what it was.
    if !std::io::stdout().is_terminal() {
        let _ = std::io::stdout().write_all(text.as_bytes());
        return;
    }
    let code = file.as_ref().and_then(|f| code::language(f));
    let asked = term::Tty::open().map(|mut t| t.ask());
    let Ok((size, true)) = asked else { return print::text(&text, code.as_deref()) };
    let mut page = page::Page::new(size.cols.min(100) * size.cell.0, size.unit());
    page.dir = file.and_then(|f| std::path::absolute(f).ok()?.parent().map(PathBuf::from)).unwrap_or(".".into());
    page.code = code;
    if let Err(e) = print::pictures(&mut page, text.strip_suffix('\n').unwrap_or(&text), size, all) {
        fail(e);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args == ["--version"] {
        return println!("md-editor {}", env!("CARGO_PKG_VERSION"));
    }
    if args == ["--many"] {
        return many().unwrap_or_default();
    }
    std::process::exit(one(args, &mut std::io::stdout()));
}

/// For the tests: takes one order after the other, so that not each of them starts a program. An order is the number of its
/// words, then each with its length before it. The answer is how it ended and the length of what it said, and then that.
fn many() -> std::io::Result<()> {
    use std::io::{BufRead, Read};
    let (mut from, mut to) = (std::io::stdin().lock(), std::io::stdout().lock());
    let number = |from: &mut std::io::StdinLock| -> std::io::Result<Option<usize>> {
        let mut line = String::new();
        from.read_line(&mut line)?;
        Ok(line.trim().parse().ok())
    };
    while let Some(words) = number(&mut from)? {
        let mut args = vec![];
        for _ in 0..words {
            let mut word = vec![0; number(&mut from)?.unwrap_or(0)];
            from.read_exact(&mut word)?;
            args.push(String::from_utf8_lossy(&word).into_owned());
        }
        let mut said = vec![];
        // 101 is how a program ends that has panicked.
        let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(args, &mut said))).unwrap_or(101);
        writeln!(to, "{end} {}", said.len())?;
        to.write_all(&said)?;
        to.flush()?;
    }
    Ok(())
}

/// The program with these words: how it ends.
fn one(args: Vec<String>, say: &mut dyn Write) -> i32 {
    let mut args = args.into_iter();
    let (mut file, mut keys, mut shot, mut out, mut each) = (None, None, None, None, false);
    let (mut trace, mut lines, mut notes, mut read, mut fixed) = (false, false, None, false, false);
    let (mut print, mut all, mut with) = (false, false, app::With::default());
    let (mut cols, mut rows, mut line, mut same) = (100, 40, 1, None);
    #[cfg(feature = "skia")]
    page::BY_SKIA.store(false, std::sync::atomic::Ordering::Relaxed);
    while let Some(a) = args.next() {
        match a.as_str() {
            // A trial: who draws the page, if it is not Core Text and Core Graphics.
            #[cfg(feature = "skia")]
            "--by" => page::BY_SKIA.store(args.next().as_deref() == Some("skia"), std::sync::atomic::Ordering::Relaxed),
            "--keys" => keys = args.next(),
            "--shot" => shot = args.next(),
            "--same" => same = args.next(),
            "--out" => out = args.next(),
            "--each" => each = true,
            // The file for the comments, as ph view has it.
            "--notes" => notes = args.next().map(PathBuf::from),
            // As vim -R: only to read, until one types.
            "-R" => read = true,
            // As vim -M: and i does not go on to editing.
            "-M" => (read, fixed) = (true, true),
            // The three colours that lead, as rrggbb,rrggbb,rrggbb.
            "--theme" => {
                let one = |h: &str| u32::from_str_radix(h, 16).ok().map(|v| ((v >> 16) as u8, (v >> 8) as u8, v as u8));
                let all: Option<Vec<page::Rgb>> = args.next().and_then(|t| t.split(',').map(one).collect());
                if let Some(Ok(l)) = all.map(<[page::Rgb; 3]>::try_from) {
                    let _ = page::LEAD.set(l);
                }
            }
            // Comments that are only shown.
            "--sent" => with.sent = args.next().map(PathBuf::from),
            // Keys that end the page while one reads, as y=yes,o=send. The output has the key and the line one was at.
            "--ends" => with.ends = args.next().unwrap_or_default().split(',').filter_map(|e| e.split_once('=')).map(|(k, w)| (k.into(), w.into())).collect(),
            // What Tab runs in place of the page, while one reads.
            "--tab" => with.other = args.next(),
            // What r on a block for a shell runs, while one reads, with the block on its input.
            "--run" => with.run = args.next(),
            // What the bottom row names when a page that is only to read would be changed.
            "--edit" => with.edit = args.next(),
            "--print" => print = true,
            "--all" => all = true,
            "--trace" => trace = true,
            "--lines" => lines = true,
            "--size" => (cols, rows) = args.next().and_then(|s| s.split_once('x').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((100, 40)),
            a if a.strip_prefix('+').is_some_and(|n| n.parse::<usize>().is_ok()) => line = a[1..].parse().unwrap_or(1),
            "--help" | "-h" => {
                file = None;
                break;
            }
            a if a.starts_with('-') && a.len() > 1 => {
                eprintln!("{a} is not known. md-editor without a file says what is");
                return 2;
            }
            _ => file = Some(PathBuf::from(a)),
        }
    }
    if print {
        printed(file, all);
        return 0;
    }
    let Some(file) = file else {
        eprintln!("md-editor [-R | -M] [+LINE] FILE\n\n-R opens it to read and comment, and any key of Vim that moves along a line or changes something goes on to editing. -M opens it only to read and comment.\n--print [--all] prints it, also what comes through a pipe.\n--notes FILE is where comments go, --sent FILE has comments that are only shown, --theme A,B,C are colours as rrggbb.\n--ends y=yes,o=send are keys that close the page while one reads, and are printed with the line. --tab COMMAND is what Tab runs. --run COMMAND is what r on a block for a shell runs, with the block on its input. --edit WORDS says how the page can be changed when it is only to read.\n\nWith --keys KEYS it goes without a terminal, for the tests: --shot PNG --out FILE --size 100x40 --each --trace --lines --notes FILE");
        return 2;
    };
    if !read && code::language(&file).is_some() {
        eprintln!("{} is no Markdown, and only that is edited here. With -R it opens to read and comment.", file.display());
        return 2;
    }
    let (disk, text) = disk::Disk::open(file).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    });
    let Some(keys) = keys else {
        if let Err(e) = screen::run(disk, text, notes, line, read, fixed, with).map(|ended| ended.iter().for_each(|e| println!("{e}"))) {
            // The terminal may be gone.
            let _ = std::io::stderr().write_all(format!("{e}\n").as_bytes());
            return 1;
        }
        return 0;
    };
    let size = Size { cols, rows, cell: (16, 33) };
    let mut a = App::new(disk, text, size, notes);
    a.layers = !lines;
    if lines {
        // Beside Neovim, so from the first letter: opening the page has put the cursor behind the mark of a title.
        a.ed.set_cursor(1, 0);
    }
    a.open_to(read, fixed);
    a.with(with);
    a.start(line);
    a.show();
    let (mut times, mut hidden, mut beside, mut strips) = (vec![], 0, 0, HashMap::new());
    for k in typed(&keys) {
        let t = Instant::now();
        a.key(&k);
        a.show();
        let laid = t.elapsed();
        let over = a.over();
        let high = ROWS * 33;
        let mut drawn = 0;
        for n in a.top.div_euclid(ROWS as i64)..=(a.top + a.shown() - 1).div_euclid(ROWS as i64) {
            let sign = a.page.sign((n as usize * high) as f64, high as f64, &over);
            if strips.insert(n, sign) != Some(sign) {
                std::hint::black_box(a.page.strip((n as usize * high) as f64, high, &over));
                drawn += 1;
            }
        }
        if trace {
            // What Neovim is asked too, one line for each key.
            let text = a.ed.lines().join("\n").replace('\\', "\\\\").replace('\n', "\\n");
            let _ = writeln!(say, "=\t{}\t{} {}\t{}\t{:.0}\t{}", a.ed.mode().replace('\u{16}', "^V"), a.ed.cursor().0, a.ed.cursor().1, text, a.page.height, a.top);
        }
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        let bare = !a.insert();
        // While a command waits for more the cursor is where it was, and in a line without letters anywhere.
        let seen = if bare { !a.layers || a.seen() || a.ed.recording().is_some() } else { a.page.find(a.cursor()).is_some_and(|c| c.2) };
        // On a line as a whole the cursor is not shown.
        let seen = seen || over.cursor.is_none();
        hidden += !seen as usize;
        // From the place in the file to the page and back is the same place. Marks in the margin are passed over,
        // and so are the place behind a line and the spaces before it.
        let row = a.page.find(a.cursor()).map(|c| (c.0, c.1.x));
        let back = row.and_then(|(row, x)| a.page.at_row(row, x, a.insert()));
        let margin = row.and_then(|(row, _)| a.page.at_row(row, 0.0, a.insert())).is_some_and(|text| a.cursor() < text);
        let (line, byte) = a.ed.cursor();
        let text = &a.ed.lines()[line - 1];
        let behind = byte >= text.len() || text[..byte].trim_matches([' ', '>']).is_empty() || lists::lead(text).is_some_and(|l| byte < l.words);
        let off = seen && (a.layers || a.insert()) && over.cursor.is_some() && !margin && !behind && !(bare && a.page.near(a.cursor(), a.cursor() - byte, a.cursor() - byte + text.len()).is_none()) && back != Some(a.cursor());
        beside += off as usize;
        if off {
            let _ = writeln!(say, "{k:?} {} {:?} at {} comes back as {back:?} in {:?}", a.ed.mode(), a.ed.cursor(), a.cursor(), a.ed.lines()[line - 1]);
        }
        if each || !seen {
            let _ = writeln!(say, "{k:?} {} {:?} {} laid {} in {:.1} ms, {drawn} strips, {:.1} ms{}", a.ed.mode(), a.ed.cursor(), a.ed.unfinished_command(), a.page.anew, laid.as_secs_f64() * 1000.0, times[times.len() - 1], if seen { String::new() } else { format!("  HIDDEN {:?}", &a.ed.lines()[a.ed.cursor().0.saturating_sub(3)..(a.ed.cursor().0 + 2).min(a.ed.lines().len())]) });
        }
        if read && a.ed.text() != a.saved {
            let _ = writeln!(say, "changed by key {} {k:?}", times.len());
            read = false;
        }
        if a.quit {
            break;
        }
    }
    times.sort_by(f64::total_cmp);
    let at = |p: f64| times.get(((times.len() as f64 * p) as usize).min(times.len().max(1) - 1)).copied().unwrap_or(0.0);
    let _ = writeln!(say, "{} keys, half in {:.1} ms, 95 of 100 in {:.1}, the slowest {:.1}; cursor on something hidden {hidden} times, beside its place {beside} times; {} {:?} {}", times.len(), at(0.5), at(0.95), at(1.0), a.ed.mode(), a.ed.cursor(), a.says);
    if let Some(f) = out {
        let _ = std::fs::write(f, a.ed.text());
    }
    if let Some(f) = same {
        let (w, h) = (cols * 16, a.shown() as usize * 33);
        let px = page::grounded(a.page.strip((a.top * 33) as f64, h, &a.over()));
        match apart(&f, &px, w, h) {
            Some(n) if n < 2 => {}
            n => {
                let _ = writeln!(say, "it looks different: {}", n.map_or("another size, or no picture".into(), |n| format!("{n} of 1000 pixels")));
                return 1;
            }
        }
    }
    if let Some(f) = shot {
        let (w, h) = (cols * 16, a.shown() as usize * 33);
        let px = page::grounded(a.page.strip((a.top * 33) as f64, h, &a.over()));
        let _ = std::fs::write(f, png(px, w, h).unwrap_or_default());
    }
    0
}
