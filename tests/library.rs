// The reader in another program: what the board does with it.
use md_editor::{Reader, Size, With};
use std::path::PathBuf;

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
    assert!(r.foot().0.contains("two.md"), "{}", r.foot().0);
    assert_ne!(was, r.sign(0, 29));
    r.key("\x7f");
    assert!(r.foot().0.contains("one.md"), "{}", r.foot().0);

    // To a line, and whether a key is the board's own.
    r.go(3);
    assert_eq!((r.line(), r.reading("y")), (3, true));
    r.go(1);
    assert_eq!(r.line(), 1);
    for (keys, y, n) in [("/sec\r", true, false), ("\x0c", true, true), ("v", false, false), ("\x1b", true, true), ("2", false, false), ("\x1b", true, true), ("gg", true, true)] {
        keys.chars().for_each(|k| assert!(!r.key(&k.to_string())));
        assert_eq!((r.reading("y"), r.reading("n")), (y, n), "{keys:?}");
    }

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
    let row = r.foot().0.to_string();
    assert!(row.contains("Down, then Enter opens two.md") && row.contains("Tab yes, no, parts   Backspace back") && !row.contains("closes"), "{row}");
    for k in ["q", "V", "q", "\x1b", "d", "q", "\x03", "q"] {
        assert!(!r.key(k), "{k:?} closes it: {}", r.foot().0);
    }
    // In normal mode Down goes a line down, and ]l to the link.
    let mut r = open(own);
    r.key("w");
    assert!(r.foot().0.contains("]l, then Enter opens two.md"), "{}", r.foot().0);
    ["]", "l", "\r"].iter().for_each(|k| assert!(!r.key(k)));
    assert!(r.foot().0.contains("two.md") && r.foot().0.contains("1/1"), "{}", r.foot().0);

    // Without them it is as ever.
    let mut r = open(With { other: Some("x".into()), ..With::default() });
    assert!(r.foot().0.contains("Tab switches   q closes"), "{}", r.foot().0);
    assert!(r.key("q"));
}
