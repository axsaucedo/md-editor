// The reader for a program that has a screen of its own, as the board: it is told keys and the mouse, and gives pictures of
// rows. It writes nothing to the terminal. The command phantom-markdown is made of the same parts.
pub mod app;
pub mod code;
pub mod comments;
pub mod disk;
pub mod field;
pub mod lists;
pub mod tables;
pub mod page;
pub mod print;
pub mod screen;
pub mod term;

use objc2_core_foundation::*;
use objc2_core_graphics::*;
use std::path::PathBuf;

pub use app::With;
pub use term::Size;

/// One open page, only to read and to comment.
pub struct Reader(app::App, std::cell::OnceCell<page::Over>);

impl Reader {
    /// The size is that of the whole reader, with the row at the bottom.
    pub fn open(file: PathBuf, notes: Option<PathBuf>, line: usize, size: Size, with: With) -> Result<Reader, String> {
        let (disk, text) = disk::Disk::open(file)?;
        let mut a = app::App::new(disk, text, size, notes);
        a.open_to(true, true);
        a.with(with);
        a.start(line);
        a.show();
        Ok(Reader(a, Default::default()))
    }

    /// A key by the name that term::Tty gives it. True when it has closed the page: ended() says how.
    pub fn key(&mut self, k: &str) -> bool {
        self.1.take();
        self.0.key(k);
        self.0.show();
        self.0.quit
    }

    pub fn paste(&mut self, text: &str) {
        self.1.take();
        self.0.paste(text);
        self.0.show();
    }

    /// The button as the terminal numbers it, and the place in pixels from the corner of the reader.
    pub fn mouse(&mut self, button: u32, x: f64, y: f64, press: bool) {
        self.1.take();
        self.0.mouse(button, x, y, press);
        self.0.show();
    }

    pub fn resize(&mut self, size: Size) {
        self.1.take();
        self.0.resize(size);
    }

    /// To be called twice a second when nothing else comes. True when the page or its comments have changed.
    pub fn idle(&mut self) -> bool {
        self.1.take();
        let news = self.0.idle();
        if news {
            self.0.show();
        }
        news
    }

    /// Whether all of the page is laid out. If not, each idle() does a piece of the rest, so call it more often until then.
    pub fn finished(&self) -> bool {
        self.0.page.whole
    }

    /// The key of With::ends that closed it and the line, as "y 12", or none after q.
    pub fn ended(&self) -> Option<&str> {
        self.0.ended.as_deref()
    }

    /// Tab, for a program that has a use of its own for that key: it goes to the next link of the paragraph one is at, or with
    /// false to the one before, and says whether there was one. If not, the key is the program's.
    pub fn tab(&mut self, on: bool) -> bool {
        self.1.take();
        let went = self.0.tab(on);
        self.0.show();
        went
    }

    /// Whether a key of With::ends would count now, so that the program can take it, or another key of its own, itself.
    pub fn reading(&self, k: &str) -> bool {
        self.0.free(k)
    }

    /// The line of the file that one is on, from 1.
    pub fn line(&self) -> usize {
        self.0.ed.cursor().0
    }

    /// To a line of the file. Does nothing while a comment is typed.
    pub fn go(&mut self, line: usize) {
        self.1.take();
        self.0.to_line(line);
        self.0.show();
    }

    /// How many rows the page has on the screen.
    pub fn rows(&self) -> usize {
        self.0.shown() as usize
    }

    /// Some rows as they are on the screen, one picture of RGBA, as wide as the reader.
    pub fn picture(&self, first: usize, rows: usize) -> Vec<u8> {
        let a = &self.0;
        page::straight(a.page.strip(self.top(first), rows * a.size.cell.1, self.over()))
    }

    /// A number for what picture() would show: as long as it is the same, there is nothing new to draw.
    pub fn sign(&self, first: usize, rows: usize) -> u64 {
        let a = &self.0;
        a.page.sign(self.top(first), (rows * a.size.cell.1) as f64, self.over())
    }

    /// Whether something selected is in these rows. ph looks for its colour only in rows whose picture cells are bold, so a
    /// program that places the rows makes those bold, from the first cell to the last.
    pub fn picked(&self, first: usize, rows: usize) -> bool {
        let from = self.top(first);
        let to = from + (rows * self.0.size.cell.1) as f64;
        self.over().picked.iter().any(|p| p.y < to && p.y + p.h > from)
    }

    /// What lies over the page, worked out once for all of its rows.
    fn over(&self) -> &page::Over {
        self.1.get_or_init(|| self.0.over())
    }

    /// A program may ask for a row above the screen too, as a negative number in a usize.
    fn top(&self, first: usize) -> f64 {
        (self.0.top + first as i64) as f64 * self.0.size.cell.1 as f64
    }

    /// Words that go into the clipboard, once. Ask after each key and click.
    pub fn copied(&mut self) -> Option<String> {
        self.0.copies.take()
    }

    /// The row at the bottom with its colours, and where the cursor is in it.
    /// The last cells of the row, if it is not as long as the page is wide, belong on the colour that it ends with.
    pub fn foot(&self) -> (&str, Option<usize>) {
        (&self.0.foot.0, self.0.foot.1)
    }
}

pub fn png(mut px: Vec<u8>, w: usize, h: usize) -> Option<Vec<u8>> {
    let space = CGColorSpace::new_device_rgb()?;
    let data = CFMutableData::new(None, 0)?;
    // SAFETY: the context reads px, which is that large and lives longer, and the rest are plain calls.
    unsafe {
        let ctx = CGBitmapContextCreate(px.as_mut_ptr().cast(), w, h, 8, w * 4, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?;
        let image = CGBitmapContextCreateImage(Some(&ctx))?;
        let to = objc2_image_io::CGImageDestination::with_data(&data, &CFString::from_static_str("public.png"), 1, None)?;
        to.add_image(&image, None);
        to.finalize().then(|| data.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often the page is laid out cannot be seen from outside, only felt.
    #[test]
    fn a_page_is_laid_out_once_to_open_it() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/once");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("one.md");
        let size = Size { cols: 100, rows: 40, cell: (16, 33) };
        for front in ["", "\n\n", "---\ntitle: x\n---\n", "---\ntitle: x\n---\n\n"] {
            std::fs::write(&file, format!("{front}# One\n\n{}", "Some words and [a link](b.md).\n\n".repeat(300))).unwrap();
            for line in [1, 200] {
                let r = Reader::open(file.clone(), None, line, size, With::default()).unwrap();
                assert_eq!((r.0.page.times, r.line() >= line), (1, true), "{front:?} at line {line}");
            }
        }
    }
}
