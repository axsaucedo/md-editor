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

    // A comment, in which y is a letter. Then y ends it.
    for k in ["j", "\r", "y", "\r"] {
        assert!(!r.key(k), "{k:?}");
    }
    assert!(std::fs::read_to_string(&notes).unwrap().contains("one.md:3: y"));
    assert!(r.key("y"));
    assert_eq!(r.ended(), Some("y 3"));

    let start = std::time::Instant::now();
    (0..100).for_each(|_| drop(std::hint::black_box(r.picture(0, 29))));
    println!("a screen of 80 by 29 in {:.2} ms", start.elapsed().as_secs_f64() * 10.0);
}
