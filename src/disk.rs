// The file on the disk. A save is whole or not at all, what the file is like stays as it is, and words
// that are not saved yet are kept apart, so that they are there after a crash or a closed pane.
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

type Stamp = Option<(SystemTime, u64, u64)>;

/// One file, and how it was when we last read or wrote it.
pub struct Disk {
    pub path: PathBuf,
    raw: Option<String>,
    stamp: Stamp,
    /// It begins with a byte order mark.
    bom: bool,
    /// Its lines end as those of Windows.
    crlf: bool,
}

fn stamp(path: &Path) -> Stamp {
    fs::metadata(path).ok().and_then(|m| Some((m.modified().ok()?, m.len(), m.ino())))
}

/// A number for what is in a file, to be kept with words that are not saved. Empty for a file that is not there.
fn known(raw: Option<&str>) -> String {
    raw.map_or(String::new(), |r| {
        let mut h = DefaultHasher::new();
        r.hash(&mut h);
        format!("{:x}", h.finish())
    })
}

fn gif(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif"))
}

impl Disk {
    /// The file and its text. A name that is not there yet is a new file, as in Vim.
    pub fn open(path: PathBuf) -> Result<(Disk, String), String> {
        sweep(&path);
        // A GIF behind a link is in the folder of the file itself, and a page shows pictures from its own folder.
        let path = Some(&path).filter(|p| gif(p)).and_then(|p| fs::canonicalize(p).ok()).unwrap_or(path);
        let mut d = Disk { path, raw: None, stamp: None, bom: false, crlf: false };
        let text = d.read()?;
        Ok((d, text))
    }

    /// A GIF is shown as a page that has only that picture, and is never written.
    pub fn film(&self) -> bool {
        gif(&self.path)
    }

    /// Read it again, and take what it is now as what we know.
    pub fn read(&mut self) -> Result<String, String> {
        // A page of a stranger can be a link to a device that never ends.
        if self.path.metadata().is_ok_and(|m| m.file_type().is_char_device()) {
            return Err(format!("{} is a device and no file", self.path.display()));
        }
        let now = stamp(&self.path);
        if self.film() {
            File::open(&self.path).map_err(|e| format!("{}: {e}", self.path.display()))?;
            self.stamp = now;
            let name = self.path.file_name().unwrap_or_default().to_string_lossy();
            if name.contains(['<', '>', '\\', '\n']) || name.contains("%20") {
                return Err(format!("its name has signs that no page can have for a picture: {}", self.path.display()));
            }
            return Ok(format!("![{}](<{name}>)\n", name.replace(['[', ']'], " ")));
        }
        self.raw = match fs::read_to_string(&self.path) {
            Ok(t) => Some(t),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) if e.kind() == ErrorKind::InvalidData => return Err(format!("not text in UTF-8: {}", self.path.display())),
            Err(e) => return Err(format!("{}: {e}", self.path.display())),
        };
        // Not before: what could not be read is still somebody else's.
        self.stamp = now;
        let raw = self.raw.as_deref().unwrap_or("");
        let text = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        self.bom = text.len() < raw.len();
        let breaks = text.matches('\n').count();
        self.crlf = breaks > 0 && text.matches("\r\n").count() == breaks;
        Ok(if self.crlf { text.replace("\r\n", "\n") } else { text.into() })
    }

    /// What is there now is newer than the words in the editor, so it counts as written by somebody else.
    pub fn is_newer(&mut self) {
        (self.raw, self.stamp) = (None, None);
    }

    pub fn is_empty(&self) -> bool {
        fs::metadata(&self.path).is_ok_and(|m| m.len() == 0)
    }

    /// Whether somebody else has written it since.
    pub fn changed(&mut self) -> bool {
        let now = stamp(&self.path);
        if now == self.stamp {
            return false;
        }
        let other = match fs::read_to_string(&self.path) {
            Ok(t) => Some(t) != self.raw,
            // Gone, so that nothing is written over.
            Err(e) => e.kind() != ErrorKind::NotFound,
        };
        if !other {
            self.stamp = now;
        }
        other
    }

    pub fn save(&mut self, text: &str) -> Result<(), String> {
        if self.film() {
            return Err("a GIF is only to read".into());
        }
        let mut raw = if self.crlf { text.replace('\n', "\r\n") } else { text.into() };
        if self.bom {
            raw.insert(0, '\u{feff}');
        }
        put(&self.path, raw.as_bytes(), true).map_err(|e| format!("not written: {e}"))?;
        (self.raw, self.stamp) = (Some(raw), stamp(&self.path));
        Ok(())
    }
}

/// Take away what a program left beside the page when it was ended in the middle of a save.
fn sweep(path: &Path) {
    let path = fs::canonicalize(path).unwrap_or(path.into());
    let start = format!(".{}.", path.file_name().unwrap_or_default().to_string_lossy());
    for e in path.parent().and_then(|d| fs::read_dir(d).ok()).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let pid = name.strip_prefix(&start).and_then(|n| n.strip_suffix(".new")).and_then(|n| n.parse::<i32>().ok());
        // SAFETY: signal 0 only asks whether it runs.
        if pid.is_some_and(|p| p > 0 && unsafe { libc::kill(p, 0) } != 0) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Write a file beside it and put that in its place, so that nobody ever sees half of it.
/// `sure` waits until it is on the disk itself, which takes some milliseconds.
pub fn put(path: &Path, bytes: &[u8], sure: bool) -> std::io::Result<()> {
    // What a link stands for is written, and the link stays.
    let path = &fs::canonicalize(path).unwrap_or(path.into());
    let is = match File::options().write(true).open(path) {
        Ok(f) => Some(f.metadata()?),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        // It may not be written, so it is not replaced either.
        Err(e) => return Err(e),
    };
    // Under two names it is one file, and stays that.
    if is.as_ref().is_some_and(|m| m.nlink() > 1 || tagged(path)) {
        return over(path, bytes, sure);
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let new = path.with_file_name(format!(".{name}.{}.new", std::process::id()));
    let made = (|| {
        let mut f = File::options().write(true).create_new(true).open(&new)?;
        if is.is_some() {
            // Who may read it, its tags and all else that the Mac knows of it.
            #[cfg(target_os = "macos")]
            {
                use std::os::unix::ffi::OsStrExt;
                let c = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
                // SAFETY: two paths that end in a zero, and no state.
                unsafe { libc::copyfile(c(path)?.as_ptr(), c(&new)?.as_ptr(), std::ptr::null_mut(), libc::COPYFILE_METADATA) };
            }
            #[cfg(not(target_os = "macos"))]
            {
                // One of another owner or group is written in place, since a new one would be ours.
                let (was, now) = (fs::metadata(path)?, f.metadata()?);
                if (was.uid(), was.gid()) != (now.uid(), now.gid()) {
                    return Err(ErrorKind::PermissionDenied.into());
                }
                fs::set_permissions(&new, was.permissions())?;
            }
        }
        f.write_all(bytes)?;
        if sure {
            f.sync_all()?;
        }
        fs::rename(&new, path)
    })();
    if made.is_err() {
        let _ = fs::remove_file(&new);
    }
    match made {
        // The file may be written and its folder not.
        Err(e) if e.kind() == ErrorKind::PermissionDenied && is.is_some() => over(path, bytes, sure),
        made => made,
    }
}

/// The Mac copies all that there is to a file.
#[cfg(target_os = "macos")]
fn tagged(_: &Path) -> bool {
    false
}

/// Whether a file has more to it than its mode, such as tags or a list of who may read it. Then it is written in place.
#[cfg(not(target_os = "macos"))]
fn tagged(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else { return false };
    let mut all = [0u8; 4096];
    // SAFETY: a path that ends in a zero, and room of the size that is said.
    let n = unsafe { libc::listxattr(name.as_ptr(), all.as_mut_ptr().cast(), all.len()) };
    // More than there is room for are some too. A file system without any says so by another error.
    n < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ERANGE) || all[..n.max(0) as usize].split(|b| *b == 0).any(|n| !n.is_empty() && n != b"security.selinux")
}

/// Write into the file itself, where none can take its place. It is never empty on the way, and if the new text does not
/// go in, as on a full disk, the old one is put back.
fn over(path: &Path, bytes: &[u8], sure: bool) -> std::io::Result<()> {
    let was = fs::read(path)?;
    let into = |bytes: &[u8]| {
        let mut f = File::options().write(true).open(path)?;
        f.write_all(bytes)?;
        f.set_len(bytes.len() as u64)?;
        if sure { f.sync_all() } else { Ok(()) }
    };
    into(bytes).inspect_err(|_| {
        let _ = into(&was);
    })
}

/// Where words are kept that are not saved: one file for each program that runs, which begins with the
/// name of its page and, behind a zero byte, with a number for the text that they were typed on.
/// A lock that ends with the program tells whether it still runs.
pub struct Guard {
    dir: PathBuf,
    name: String,
    _lock: File,
    /// What it holds now.
    kept: Option<String>,
}

/// Words that a program left behind.
pub struct Left {
    file: PathBuf,
    pub text: String,
    pub ago: String,
    /// Somebody else has written the page since.
    pub newer: bool,
}

impl Guard {
    pub fn new() -> std::io::Result<Guard> {
        let home = || Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/state"));
        let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).or_else(home).unwrap_or_else(std::env::temp_dir);
        let dir = state.join("phantom-markdown");
        fs::create_dir_all(&dir)?;
        // Words of a page that others may not read are not for them here either.
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let name = format!("{}-{since}", std::process::id());
        let lock = File::create(dir.join(format!("{name}.lock")))?;
        lock.lock()?;
        Ok(Guard { dir, name, _lock: lock, kept: None })
    }

    fn file(&self) -> PathBuf {
        self.dir.join(format!("{}.unsaved", self.name))
    }

    /// Keep the words of a page, or let go of them when there is nothing to lose.
    pub fn keep(&mut self, disk: &Disk, text: Option<&str>) {
        let file = self.file();
        match text {
            Some(text) if self.kept.as_deref() == Some(text) => {}
            Some(text) => {
                let page = std::path::absolute(&disk.path).unwrap_or(disk.path.clone());
                let new = file.with_extension("new");
                let done = fs::write(&new, format!("{}\0{}\n{text}", page.display(), known(disk.raw.as_deref()))).and_then(|_| fs::rename(&new, &file));
                if done.is_ok() {
                    self.kept = Some(text.into());
                }
            }
            None if self.kept.is_some() => {
                let _ = fs::remove_file(&file);
                self.kept = None;
            }
            None => {}
        }
    }

    /// Whether these words are on the disk now.
    pub fn holds(&self, text: &str) -> bool {
        self.kept.as_deref() == Some(text)
    }

    /// What a program that no longer runs has left of this page, the newest first.
    pub fn left(&self, disk: &Disk) -> Option<Left> {
        // By a link it is the same page.
        let real = |p: &Path| fs::canonicalize(p).or_else(|_| std::path::absolute(p)).unwrap_or(p.into());
        let page = real(&disk.path);
        let mut all: Vec<(SystemTime, PathBuf, String, bool)> = vec![];
        // Words from when the program was called md-editor are in the folder of that name.
        let before = self.dir.with_file_name("md-editor");
        for e in [&self.dir, &before].into_iter().filter_map(|d| fs::read_dir(d).ok()).flatten().flatten() {
            let file = e.path();
            if file.extension().is_none_or(|x| x != "unsaved") || file == self.file() {
                continue;
            }
            let runs = File::open(file.with_extension("lock")).is_ok_and(|l| l.try_lock().is_err());
            let Ok(all_of_it) = fs::read_to_string(&file) else { continue };
            if let Some((head, text)) = all_of_it.split_once('\n')
                && let (name, was) = head.split_once('\0').map_or((head, None), |(name, was)| (name, Some(was)))
                && real(Path::new(name)) == page
                && !runs
                && let Ok(at) = e.metadata().and_then(|m| m.modified())
            {
                // Without that number nobody knows, and then nothing is written over.
                let newer = disk.raw.is_some() && was != Some(known(disk.raw.as_deref()).as_str());
                all.push((at, file, text.into(), newer));
            }
        }
        let (at, file, text, newer) = all.into_iter().max_by_key(|a| a.0)?;
        let minutes = at.elapsed().unwrap_or_default().as_secs() / 60;
        let ago = match minutes {
            0 => "a moment ago".into(),
            1..=119 => format!("{minutes} minutes ago"),
            120..=2879 => format!("{} hours ago", minutes / 60),
            _ => format!("{} days ago", minutes / 1440),
        };
        Some(Left { file, text, ago, newer })
    }
}

impl Drop for Guard {
    /// Its words stay, if there are any: only who leaves in peace has let go of them before.
    fn drop(&mut self) {
        let _ = fs::remove_file(self.dir.join(format!("{}.lock", self.name)));
    }
}

impl Left {
    /// They are in the page again, or the same as the file.
    pub fn done(&self) {
        let _ = fs::remove_file(&self.file);
        let _ = fs::remove_file(self.file.with_extension("lock"));
    }

    /// Not wanted now. They are not thrown away, and not asked for again. Says where they are.
    pub fn aside(&self) -> PathBuf {
        let to = self.file.with_extension("left");
        let _ = fs::rename(&self.file, &to);
        let _ = fs::remove_file(self.file.with_extension("lock"));
        to
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_save_keeps_the_mode_and_the_tags() {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("tmp/saved.md");
        let name = std::ffi::CString::new(at.to_str().unwrap()).unwrap();
        for tag in [false, true] {
            let _ = fs::remove_file(&at);
            fs::write(&at, "old and longer").unwrap();
            fs::set_permissions(&at, fs::Permissions::from_mode(0o640)).unwrap();
            let mut says = [0u8; 8];
            // SAFETY: names that end in a zero, and room of the size that is said.
            unsafe {
                assert!(!tag || libc::setxattr(name.as_ptr(), c"user.tag".as_ptr(), c"red".as_ptr().cast(), 3, 0) == 0);
                put(&at, b"new", true).unwrap();
                assert!(!tag || libc::getxattr(name.as_ptr(), c"user.tag".as_ptr(), says.as_mut_ptr().cast(), 8) == 3 && &says[..3] == b"red");
            }
            assert_eq!((fs::read(&at).unwrap(), fs::metadata(&at).unwrap().mode() & 0o777), (b"new".to_vec(), 0o640));
        }
    }
}
