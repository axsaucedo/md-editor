// The reader in another program: what the board does with it.
use md_editor::{Reader, Size, With};
use std::path::PathBuf;

/// The last row without its colours.
fn words(r: &Reader) -> String {
    r.foot().0.split('\x1b').enumerate().map(|(i, p)| if i == 0 { p } else { p.split_once('m').map_or("", |p| p.1) }).collect()
}

#[test]
fn a_page_in_another_program() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (page, notes) = (dir.join("one.md"), dir.join("one.notes.txt"));
    std::fs::write(&page, "[there](two.md) and words\n\nsecond\n").unwrap();
    std::fs::write(dir.join("two.md"), "# Two\n\nwords\n").unwrap();
    let size = || Size { cols: 80, rows: 30, cell: (16, 33) };
    let with = With { ends: vec![("y".into(), "yes".into())], ..With::default() };
    let mut r = Reader::open(page, Some(notes.clone()), 1, size(), with).unwrap();
    assert_eq!(r.rows(), 29);

    // One picture of all rows is the same as the rows one by one.
    let (row, all) = (80 * 16 * 33 * 4, r.picture(0, 29));
    assert_eq!(all.len(), row * 29);
    (0..29).for_each(|y| assert!(r.picture(y, 1) == all[y * row..][..row], "row {y}"));

    // A click on the link, and back.
    let was = r.sign(0, 29);
    r.mouse(0, 130.0, 60.0, true);
    r.mouse(0, 130.0, 60.0, false);
    assert!(words(&r).contains("two.md"), "{}", words(&r));
    assert_ne!(was, r.sign(0, 29));
    r.key("\x7f");
    assert!(words(&r).contains("one.md"), "{}", words(&r));

    // To a line, and whether a key is the board's own.
    r.go(3);
    assert_eq!((r.line(), r.reading("y")), (3, true));
    r.go(1);
    assert_eq!(r.line(), 1);
    for (keys, y, n) in [("/sec\r", true, false), ("\x0c", true, true), ("v", false, false), ("\x1b", true, true), ("2", false, false), ("\x1b", true, true), ("gg", true, true)] {
        keys.chars().for_each(|k| assert!(!r.key(&k.to_string())));
        assert_eq!((r.reading("y"), r.reading("n")), (y, n), "{keys:?}");
    }

    // The rows with something selected, for ph.
    assert!(!r.picked(0, 29));
    r.key("V");
    let rows: Vec<usize> = (0..29).filter(|y| r.picked(*y, 1)).collect();
    assert!(r.picked(0, 29) && (1..=3).contains(&rows.len()) && rows.windows(2).all(|w| w[1] == w[0] + 1), "{rows:?}");
    r.key("\x1b");
    assert!(!r.picked(0, 29));

    // A comment, in which y is a letter. Then y ends it.
    for k in ["j", "\r", "y"] {
        assert!(!r.key(k), "{k:?}");
    }
    assert!(!r.reading("y"));
    r.go(1);
    assert_eq!(r.line(), 3);
    assert!(!r.key("\r"));
    assert!(std::fs::read_to_string(&notes).unwrap().contains("one.md:3: y"));
    assert!(r.key("y"));
    assert_eq!(r.ended(), Some("y 3"));

    let start = std::time::Instant::now();
    (0..100).for_each(|_| drop(std::hint::black_box(r.picture(0, 29))));
    println!("a screen of 80 by 29 in {:.2} ms", start.elapsed().as_secs_f64() * 10.0);
}

/// The program closes the page by a key of its own, and has a word of its own for Tab.
#[test]
fn a_program_with_keys_of_its_own() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-keys");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("one.md");
    std::fs::write(&page, "[there](two.md) and words\n\nsecond\n").unwrap();
    std::fs::write(dir.join("two.md"), "# Two\n").unwrap();
    let own = With { closes: Some(("Backspace".into(), "back".into())), other: Some("x".into()), switches: Some("Tab yes, no, parts".into()), ..With::default() };
    let open = |with: With| Reader::open(page.clone(), None, 1, Size { cols: 140, rows: 30, cell: (16, 33) }, with).unwrap();

    let mut r = open(own.clone());
    let row = words(&r);
    assert!(row.contains("Down, then Enter opens two.md") && row.contains("Tab yes, no, parts   Backspace back") && !row.contains("closes"), "{row}");
    for k in ["q", "V", "q", "\x1b", "d", "q", "\x03", "q"] {
        assert!(!r.key(k), "{k:?} closes it: {}", words(&r));
    }
    // In normal mode Down goes a line down, and ]l to the link.
    let mut r = open(own);
    r.key("l");
    assert!(words(&r).contains("]l, then Enter opens two.md"), "{}", words(&r));
    ["]", "l", "\r"].iter().for_each(|k| assert!(!r.key(k)));
    assert!(words(&r).contains("two.md") && words(&r).contains("1/1"), "{}", words(&r));

    // Without them it is as ever.
    let mut r = open(With { other: Some("x".into()), ..With::default() });
    assert!(words(&r).contains("Tab switches   q closes"), "{}", words(&r));
    assert!(r.key("q"));
}

/// Tab belongs to the program, and the reader takes it as long as there is a link in the paragraph.
#[test]
fn a_program_shares_tab() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-tab");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("one.md");
    std::fs::write(&page, "no link here\n\n[a](two.md) and [b](three.md) in one\n\n- a point\n  with [c](two.md)\n\nend\n").unwrap();
    std::fs::write(dir.join("two.md"), "# Two\n").unwrap();
    let with = With { other: Some("x".into()), ..With::default() };
    let mut r = Reader::open(page, None, 1, Size { cols: 140, rows: 30, cell: (16, 33) }, with).unwrap();
    assert!(!r.tab(true) && !r.tab(false), "there is no link in the first line");
    r.key("j");
    assert!(r.tab(true) && words(&r).contains("Enter opens two.md"), "{}", words(&r));
    assert!(r.tab(true) && words(&r).contains("Enter opens three.md"), "{}", words(&r));
    assert!(!r.tab(true) && words(&r).contains("Enter opens three.md"), "it stays: {}", words(&r));
    assert!(r.tab(false) && words(&r).contains("Enter opens two.md"), "{}", words(&r));
    assert!(!r.tab(false));
    r.key("j");
    assert!(r.tab(true) && words(&r).contains("Enter opens two.md") && r.line() == 6, "{} {}", r.line(), words(&r));
    r.key("\r");
    assert!(words(&r).contains("two.md") && words(&r).contains("1/1"), "{}", words(&r));
    // A comment is typed, so Tab is not a way to a link.
    r.key("\r");
    assert!(!r.tab(true));
}

/// The page scrolls by whole rows of the terminal, on which its own rows do not lie. Of one that has gone out at the top
/// nobody sees the feet of its letters alone, or the lines under its links, at any size of the letters.
#[test]
fn nothing_is_left_of_a_row_that_has_gone() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-zoom");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut text = "# A page about [links](a.md) and words with a long title that wraps over\n\nA first one with [a link](a.md) and [more](b.md), `code`, [`code in a link`](c.md) and [the last](d.md).\n\n## Work and [the way](e.md) of it\n\n| A | B |\n|---|---|\n| [in a table](f.md) | words |\n| two | [and here](g.md) |\n\n".to_string();
    (1..9).for_each(|i| text += &format!("{i}. **Point {i}** with [a file](x.md), [`src/app.rs`](y.md) and ~~old words~~, long enough that it goes over the edge of the page and has a second row with [another](z.md) link.\n\n"));
    std::fs::write(dir.join("one.md"), text).unwrap();
    let size = |cell: (usize, usize)| Size { cols: 1600 / cell.0, rows: 990 / cell.1, cell };
    let mut r = Reader::open(dir.join("one.md"), Some(dir.join("n.txt")), 1, size((16, 33)), With::default()).unwrap();
    let mut left = vec![];
    // Larger and smaller, as one does it, with the page open.
    // Then once more with a comment in the middle of a row's paragraph and one that is being typed.
    let cells = [(16, 33), (18, 37), (20, 41), (22, 45), (14, 29), (13, 27), (11, 23), (16, 33)];
    for (n, cell) in cells.into_iter().chain(cells).enumerate() {
        if n == cells.len() {
            r.go(14);
            r.key("w");
            for k in ["v", "l", "\r", "o", "n", "e", "\r"] {
                r.key(k);
            }
            r.go(16);
            r.key("\r");
            "half typed, and long enough for more than one row of the box if the letters are large".chars().for_each(|c| assert!(!r.key(&c.to_string())));
        }
        r.resize(size(cell));
        (0..60).for_each(|_| r.mouse(64, 200.0, 200.0, true));
        for step in 0..40 {
            let (wide, high) = (1600 / cell.0 * cell.0, cell.1);
            let px = r.picture(0, 1);
            // Behind the mark at the left that says where one is.
            let ink = |y: usize| (cell.1 * 2..wide).filter(|x| { let p = &px[(y * wide + x) * 4..][..4]; p[3] as usize * p[0].max(p[1]).max(p[2]) as usize / 255 > 40 }).count() > 0;
            let some = (0..high).take_while(|y| ink(*y)).count();
            let none = (some..high).take_while(|y| !ink(*y)).count();
            if some > 0 && some <= high / 6 && none > 1 {
                left.push((cell, step, some));
            }
            r.key("\x05");
        }
    }
    assert!(left.is_empty(), "size, step and how many pixels are left: {left:?}");
}

/// However long the page is and however many comments it has: a key and a new screen behind it, row by row as the board asks
/// for them, take less than the 16 ms of a frame. Of several tries the best counts, since the Mac does other things too.
#[test]
fn a_key_on_a_long_page_takes_no_longer_than_a_frame() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-long");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let part = |i: usize| format!("Paragraph {i} has a few words, [a link](a.md) and `code`, and it goes on until it fills more than one row of the page, as they do.");
    let text: String = (0..2500).map(|i| if i % 9 == 0 { format!("## Part {i}\n\n") } else { part(i) + "\n\n" }).collect();
    let notes: String = (0..20).map(|i| format!("one.md:{}: a comment\n    > {}\n", (i * 90 + 1) * 2 + 1, part(i * 90 + 1).replace("[a link](a.md)", "a link").replace('`', ""))).collect();
    std::fs::write(dir.join("one.md"), text).unwrap();
    std::fs::write(dir.join("n.txt"), notes).unwrap();
    let mut r = Reader::open(dir.join("one.md"), Some(dir.join("n.txt")), 1, Size { cols: 120, rows: 50, cell: (16, 33) }, With::default()).unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut slow = vec![];
    for (name, keys) in [("j", vec!["j"; 12]), ("J", vec!["J"; 8]), ("Escape", vec!["\x1b"; 3]), ("w", vec!["w"; 8]), ("Tab", vec!["\x1b", "\t", "\t", "\t"]), ("a letter in a comment", ["\x1b", "\x1b", "\r"].into_iter().chain(["a"; 10]).collect())] {
        let best = keys.iter().map(|k| {
            let t = std::time::Instant::now();
            r.key(k);
            (0..r.rows()).for_each(|y| if seen.insert(r.sign(y, 1)) { std::hint::black_box(r.picture(y, 1)); });
            t.elapsed().as_secs_f64() * 1000.0
        }).fold(f64::MAX, f64::min);
        println!("{name}: {best:.1} ms");
        if best > 16.0 {
            slow.push((name, best));
        }
    }
    // Only the optimised program has to be that quick. make test has that one.
    assert!(cfg!(debug_assertions) || slow.is_empty(), "too slow, in ms: {slow:?}");
}

/// Only what one sees is laid out when a page opens, and the rest when there is time. Nobody can tell: the same keys lead to
/// the same place and the same screen as on a page that had that time.
#[test]
fn a_page_that_is_not_finished_answers_as_one_that_is() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-open");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut text = "---\ntitle: x\n---\n# Long\n\n".to_string();
    for i in 0..600 {
        text += &match i % 11 {
            0 => format!("## Part {i}\n\n"),
            3 => format!("| A | B |\n|---|---|\n| {i} | [in it](t{i}.md) |\n| more | words |\n\n"),
            5 => format!("- point {i} with `code`\n- another\n  - inner\n\n"),
            7 => "```sh\nmake build\necho two\n```\n\n<!-- hidden -->\n\n".into(),
            _ => format!("Paragraph {i} has a few words and [a link](a{i}.md), and it goes on until it fills more than one row of the page, as they do.\n\n"),
        };
    }
    std::fs::write(dir.join("one.md"), &text).unwrap();
    let notes = "one.md:7: near\n    > Paragraph 1 has a few words\none.md:1901: far\n    > Paragraph 595 has a few words\n";
    let open = |n: usize, line: usize| {
        let notes_file = dir.join(format!("{n}/notes.txt"));
        std::fs::create_dir_all(dir.join(n.to_string())).unwrap();
        std::fs::write(&notes_file, notes).unwrap();
        Reader::open(dir.join("one.md"), Some(notes_file), line, Size { cols: 90, rows: 30, cell: (16, 33) }, With::default()).unwrap()
    };
    let keys = ["j", "k", "J", "\x04", "\x15", "\x05", "\x05", "G", "gg", "\t", "\x1b[Z", "]c", "[c", "/Paragraph 5\r", "n", "N", "50j", "30\x04", "w", "b", "V", "\x1b", "}", "{", "L", "H", "M", "zt", "zb", "300G", "*", "WHEEL", "WHEEL", "WHEEL", "CLICK", "ZOOM", "\rwords\r"];
    let mut at = 7usize;
    for run in 0..60 {
        let line = [1, 1, 400, 1700][run % 4];
        let (mut quick, mut slow) = (open(0, line), open(1, line));
        assert!(!quick.finished());
        let mut pieces = 0;
        while !slow.finished() && pieces < 200 {
            slow.idle();
            pieces += 1;
        }
        assert!((1..200).contains(&pieces), "{pieces} pieces");
        let mut done = vec![];
        for _ in 0..12 {
            at = (at * 1103 + 12345) % 1_000_003;
            let k = keys[at / 7 % keys.len()];
            done.push(k);
            (0..15).for_each(|_| _ = slow.idle());
            for r in [&mut quick, &mut slow] {
                match k {
                    "WHEEL" => (0..9).for_each(|_| r.mouse(65, 300.0, 300.0, true)),
                    "CLICK" => [true, false].into_iter().for_each(|p| r.mouse(0, 300.0, 500.0, p)),
                    "ZOOM" => r.resize(Size { cols: 80, rows: 26, cell: (18, 37) }),
                    k if k.starts_with('\x1b') => _ = r.key(k),
                    k => k.chars().for_each(|c| _ = r.key(&c.to_string())),
                }
            }
            assert_eq!((quick.line(), words(&quick)), (slow.line(), words(&slow)), "line {line}, {done:?}");
            assert!((0..quick.rows()).all(|y| quick.sign(y, 1) == slow.sign(y, 1)), "another screen: line {line}, {done:?}");
        }
    }
    // And it is quick, however long the page is.
    std::fs::write(dir.join("long.md"), text.repeat(5)).unwrap();
    let best = (0..5).map(|_| {
        let t = std::time::Instant::now();
        let r = Reader::open(dir.join("long.md"), None, 1, Size { cols: 90, rows: 30, cell: (16, 33) }, With::default()).unwrap();
        (0..r.rows()).for_each(|y| drop(std::hint::black_box(r.picture(y, 1))));
        t.elapsed().as_millis()
    }).min().unwrap();
    println!("{} lines open in {best} ms", text.lines().count() * 5);
    assert!(cfg!(debug_assertions) || best < 150, "{best} ms to open a long page");
}

/// Another program writes the page while it is open: longer, shorter, with empty lines at its end or none. It is there again
/// at once each time, and never turns in a circle: once an editor did so for hours.
#[test]
fn a_page_that_others_write_never_hangs() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-others");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let texts = ["one\n\ntwo\n", "one\n\ntwo\n\n\n\n", "one\n\ntwo\n\n\n\nthree\n\n- four\n- five\n", "\n\n\n", "", "one\n\n\n\n\n\n\n\n\n\n", "---\ntitle: x\n---\n", "---\ntitle: x\n---\n\n\n<!-- a -->\n\n\n", "| a |\n|---|\n| b |\n\n\n", "```\ncode\n\n\n```\n\n"];
        let page = dir.join("one.md");
        for old in texts {
            for new in texts {
                for keys in ["", "G", "j", "Gk", "jj", "w", "Gw", "jjj", "\rhalf", "\rwords"] {
                    std::fs::write(&page, old).unwrap();
                    let _ = std::fs::remove_file(dir.join("n.txt"));
                    let size = Size { cols: 60, rows: 20, cell: (16, 33) };
                    let mut r = Reader::open(page.clone(), Some(dir.join("n.txt")), 1, size, With::default()).unwrap();
                    keys.chars().for_each(|k| _ = r.key(&k.to_string()));
                    let _ = tell.send(format!("{old:?} becomes {new:?} behind {keys:?}"));
                    // In one step, or in place: then the file is empty for a moment, and the reader may look just then.
                    for text in if keys.len() % 2 == 0 { vec![new] } else { vec!["", new] } {
                        std::fs::write(page.with_extension("new"), text).unwrap();
                        std::fs::rename(page.with_extension("new"), &page).unwrap();
                        r.idle();
                    }
                    r.key("!");
                    r.idle();
                    ["j", "k", "G", "\x1b"].iter().for_each(|k| _ = r.key(k));
                }
            }
        }
        let _ = tell.send("done".into());
    });
    let mut last = String::new();
    while last != "done" {
        let next = told.recv_timeout(std::time::Duration::from_secs(10));
        assert!(next.is_ok(), "it hangs, or fell over: {last}");
        last = next.unwrap();
    }
}

/// Who writes a page in place empties it first. A reader that looks just then keeps the page, and so the place one is at. A
/// page that stays empty is shown so.
#[test]
fn a_page_that_is_empty_for_a_moment_keeps_its_place() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-empty");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("one.md");
    let text: String = (0..60).map(|i| format!("Paragraph {i} has some words.\n\n")).collect();
    std::fs::write(&page, &text).unwrap();
    let mut r = Reader::open(page.clone(), Some(dir.join("n.txt")), 1, Size { cols: 60, rows: 20, cell: (16, 33) }, With::default()).unwrap();
    r.go(81);
    let screen = |r: &Reader| (0..r.rows()).map(|y| r.sign(y, 1)).collect::<Vec<_>>();
    // Twice, so that the second time is no different.
    for word in ["other", "more"] {
        let was = screen(&r);
        std::fs::write(&page, "").unwrap();
        (0..5).for_each(|_| _ = r.idle());
        assert_eq!((r.line(), screen(&r) == was), (81, true), "while it is empty");
        std::fs::write(&page, text.replace("Paragraph 41 has some", &format!("Paragraph 41 has {word}"))).unwrap();
        assert!(r.idle(), "the new text is there at once");
        assert_eq!((r.line(), screen(&r) == was), (81, false), "with the new text");
    }
    std::fs::write(&page, "").unwrap();
    assert!(!r.idle());
    std::thread::sleep(std::time::Duration::from_millis(500));
    assert!(r.idle() && r.line() == 1, "it stays empty: line {}", r.line());
}

/// The board draws rows above the screen too, while it moves, and names them as negative numbers in a usize.
#[test]
fn a_row_above_the_screen_is_a_row() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-above");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("one.md"), "Some words of a paragraph.\n\n".repeat(60)).unwrap();
    let mut r = Reader::open(dir.join("one.md"), Some(dir.join("n.txt")), 1, Size { cols: 60, rows: 20, cell: (16, 33) }, With::default()).unwrap();
    r.go(61);
    r.key("V");
    let above = |n: i64| (-n) as usize;
    let on = (0..r.rows()).find(|y| r.picked(*y, 1)).expect("something is selected");
    // Three rows from above the screen on, which end before what is selected, and as many as reach it.
    assert!(!r.picked(above(3), 3) || on == 0);
    assert!(r.picked(above(3), 3 + on + 1));
    assert_eq!(r.picture(above(2), 1).len(), r.picture(0, 1).len());
    r.sign(above(2), 1);
}

/// What a page or a hand can ask of the engines without end has a limit there, and costs the page nothing.
#[test]
fn too_much_for_an_engine_is_no_fault() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-limits");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let arrows: String = (0..600).map(|i| format!("  a{i} --> a{}\n", i + 1)).collect();
    std::fs::write(dir.join("one.md"), format!("# One\n\n```mermaid\nflowchart LR\n{arrows}```\n\naaa and the end\n")).unwrap();
    let t = std::time::Instant::now();
    let mut r = Reader::open(dir.join("one.md"), None, 1, Size { cols: 90, rows: 30, cell: (16, 33) }, With::default()).unwrap();
    for k in ["/", "\\", "(", "a", "\\", ")", "\\", "{"].into_iter().chain(["9"; 11]).chain(["\\", "}", "\r", "\x1b"]) {
        r.key(k);
    }
    // The page still answers. The source of the diagram stands there in its place, a row for each line.
    for k in ["/", "e", "n", "d", "\r"] {
        r.key(k);
    }
    assert_eq!(r.line(), 607);
    assert!(t.elapsed().as_secs() < 10, "{:?}", t.elapsed());
}

/// The board shows a page row by row. A picture on it, larger than a row, is put together from the rows without a seam, and is
/// all there: the chart's own colours, on a ground that stays clear.
#[test]
fn a_picture_is_the_same_row_by_row() {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = here.join("tmp/library-picture");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(here.join("docs/charts/bars.png"), dir.join("bars.png")).unwrap();
    std::fs::write(dir.join("one.md"), "Words\n\n![bars](bars.png)\n").unwrap();
    let r = Reader::open(dir.join("one.md"), None, 1, Size { cols: 65, rows: 30, cell: (16, 33) }, With::default()).unwrap();
    let (row, all) = (65 * 16 * 33 * 4, r.picture(0, 29));
    (0..29).for_each(|y| assert!(r.picture(y, 1) == all[y * row..][..row], "row {y}"));
    // The purple of the bars, in as many rows as they are high.
    let bars = (0..29).filter(|y| all[y * row..][..row].chunks(4).filter(|p| p[0].abs_diff(160) < 16 && p[1].abs_diff(105) < 16 && p[2] > 200 && p[3] > 200).count() > 200).count();
    assert!((4..=8).contains(&bars), "{bars} rows with bars");
    // The picture's edge, left of the chart, is as clear as the page.
    assert!(all.chunks(65 * 16 * 4).skip(150).take(200).all(|l| l[108 * 4 + 3] == 0), "the picture's ground is seen");
}

/// A page with a table that is wider than it, between much text.
fn with_a_wide_table(name: &str) -> impl Fn() -> Reader {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/library-swipes");
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join(name);
    let row = |w: &str| format!("|{}\n", format!(" {w} |").repeat(14));
    let text = |n: usize| (0..n).map(|i| format!("Words {i}.\n\n")).collect::<String>();
    std::fs::write(&page, format!("{}{}{}{}\n{}", text(6), row("Unbreakablehead"), row("---"), row("unbreakablecell").repeat(12), text(60))).unwrap();
    move || Reader::open(page.clone(), None, 1, Size { cols: 100, rows: 40, cell: (16, 33) }, With::default()).unwrap()
}

/// Reports of the wheel over the table, D and U for down and up, R and L for sideways, with a wait after each.
fn swipe(r: &mut Reader, reports: &str, y: f64, wait: u64) {
    for c in reports.chars() {
        r.mouse(match c { 'U' => 64, 'D' => 65, 'L' => 66, 'R' => 67, _ => unreachable!() }, 500.0, y, true);
        std::thread::sleep(std::time::Duration::from_millis(wait));
    }
}

const TABLE: f64 = 700.0;

#[test]
fn a_swipe_sideways_moves_the_table_and_not_the_page() {
    let open = with_a_wide_table("sideways.md");
    for (mixed, wait) in [("RRRRRRDRRRRRRRRURRRRRR", 0), ("RRRRRRDDRRRRRRRRRRRRRR", 0), ("RRRRRRDRRRRRRRRURRRRRR", 20), ("LLLLLLLL", 0)] {
        let (mut a, mut b) = (open(), open());
        let was = a.sign(0, 39);
        if mixed.starts_with('L') {
            [&mut a, &mut b].into_iter().for_each(|r| swipe(r, &"R".repeat(40), TABLE, 0));
            // Both rest, so that the way back is a new swipe on each, however slow the Mac is.
            std::thread::sleep(std::time::Duration::from_millis(350));
            assert_ne!(a.sign(0, 39), was);
        }
        let was = a.sign(0, 39);
        swipe(&mut a, mixed, TABLE, wait);
        swipe(&mut b, &mixed.replace(['U', 'D'], ""), TABLE, wait);
        assert_ne!(a.sign(0, 39), was, "{mixed}: the table stands still");
        assert!(a.sign(0, 39) == b.sign(0, 39), "{mixed}: the page moved too");
    }
}

#[test]
fn a_swipe_down_moves_the_page_and_not_the_table() {
    let open = with_a_wide_table("down.md");
    // From straight to as much sideways as down, which in reports is twice as many, since a cell is twice as high as wide.
    for part in ["DDDDDDDDR", "DDDR", "DR", "RD", "RRD", "DDDDRRRR", "DDDDDDDDDDRRRRR", "RRRDDDDDD", "DDDDL", "LRD"] {
        for (times, wait) in [(4, 0), (2, 20), (1, 350)] {
            let (mut a, mut b) = (open(), open());
            let was = a.sign(0, 39);
            let mixed = part.repeat(times);
            swipe(&mut a, &mixed, TABLE, wait);
            swipe(&mut b, &mixed.replace(['L', 'R'], ""), TABLE, 0);
            assert_ne!(a.sign(0, 39), was, "{mixed}, {wait} ms: the page stands still");
            assert!(a.sign(0, 39) == b.sign(0, 39), "{mixed}, {wait} ms: the table moved too");
        }
    }
    // Sideways at once after a long scroll: the table follows after at most 8 reports. Up counts as down does, and at the top
    // of the page it leaves the table under the pointer.
    let (mut a, mut b) = (open(), open());
    swipe(&mut a, &("U".repeat(200) + &"R".repeat(8)), TABLE, 0);
    swipe(&mut b, &"U".repeat(200), TABLE, 0);
    assert!(a.sign(0, 39) != b.sign(0, 39), "the table does not follow after a long scroll");
    // One way after the other, without lifting the hand for long.
    let (mut a, mut b) = (open(), open());
    swipe(&mut a, &("R".repeat(12) + &"D".repeat(20)), TABLE, 0);
    swipe(&mut b, &"R".repeat(12), TABLE, 0);
    assert!(a.sign(0, 39) != b.sign(0, 39), "the page does not follow after a swipe sideways");
}

#[test]
fn a_swipe_sideways_ends_with_the_table() {
    let open = with_a_wide_table("ends.md");
    // Its pictures and not sign(), which also changes when a table that was never moved is pushed against its beginning.
    let mut r = open();
    let first = r.picture(0, 39);
    swipe(&mut r, "LLLLLLLLLL", TABLE, 0);
    assert!(r.picture(0, 39) == first, "before its beginning");
    swipe(&mut r, &"R".repeat(600), TABLE, 0);
    let end = r.picture(0, 39);
    assert!(end != first);
    swipe(&mut r, "RRRRRRRRRR", TABLE, 0);
    assert!(r.picture(0, 39) == end, "past its end");
    // 4 reports, since a new swipe needs them to begin and a slow Mac makes it one. What went past the end is more than that.
    swipe(&mut r, "LLLL", TABLE, 0);
    assert!(r.picture(0, 39) != end, "and it comes back at once");
    swipe(&mut r, &"L".repeat(600), TABLE, 0);
    assert!(r.picture(0, 39) == first);
    // Over words nothing moves, neither the page nor the table under them.
    swipe(&mut r, "RRRRRRRRRRDRRRRRRR", 100.0, 0);
    assert!(r.picture(0, 39) == first, "over text");
}
