// A disk that is full. In a process of its own, since the limit counts for all of it.
use phantom_markdown::disk::Disk;
use std::path::PathBuf;

#[test]
fn a_page_is_whole_when_the_disk_is_full() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/full");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (page, second) = (dir.join("page.md"), dir.join("second.md"));
    let old = "a line\n".repeat(100);
    std::fs::write(&page, &old).unwrap();
    std::fs::hard_link(&page, &second).unwrap();
    let (mut disk, _) = Disk::open(page).unwrap();
    // And one with a single name, which a new file takes the place of.
    let alone = dir.join("alone.md");
    std::fs::write(&alone, &old).unwrap();
    let (mut other, _) = Disk::open(alone.clone()).unwrap();
    // SAFETY: a limit of this process, and a signal that is then an error of the write.
    unsafe {
        let mut most: libc::rlimit = std::mem::zeroed();
        libc::getrlimit(libc::RLIMIT_FSIZE, &mut most);
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
        let full = libc::rlimit { rlim_cur: 1000, ..most };
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &full), 0);
        let saved = disk.save(&"another line\n".repeat(100));
        let moved = other.save(&"another line\n".repeat(100));
        libc::setrlimit(libc::RLIMIT_FSIZE, &most);
        assert!(saved.is_err(), "the page with two names was saved on a full disk");
        assert!(moved.is_err(), "the page with one name was saved on a full disk");
    }
    assert_eq!(std::fs::read_to_string(&second).unwrap(), old);
    assert_eq!(std::fs::read_to_string(&alone).unwrap(), old);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3, "half a file is left beside the page");
    // There is room again. A shorter text leaves nothing of the longer one behind it.
    disk.save("short\n").unwrap();
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "short\n");
}
