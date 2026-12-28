# ADR-001: One page, on our own Vim engine and our own drawer

Accepted on 2026-12-27.

**The file is the only truth.** The engine holds its text as it is. The page is laid out from that text, and each letter on the page knows its byte in the file. Marks are hidden or shown by the layout and never taken out of the text. So a save writes back what was read, plus what was typed.

**The keys come from `rustvim`,** our own engine, as a library. It gives the same as Neovim for all but a few commands, and needs nothing installed. Neovim behind the page would have every command, but everyone would need it and two programs would have to be kept in step. It is taken unchanged, at the commit that the `Makefile` names.

**The page is drawn by a small drawer of our own,** with the type of the Mac. It lays out and draws only the rows that change, and sends them as pictures. engine-2d takes ten times the memory and has no italics.

**The parts:**

| File | What it does |
|---|---|
| `src/main.rs` | the arguments, and going without a terminal for the tests |
| `src/app.rs` | one open page: cursor, view, comments, links, the row at the bottom |
| `src/page.rs`, `src/code.rs` | Markdown to a laid out page, and colours for code |
| `src/picture.rs` | pictures and diagrams, and what is wider than the page |
| `src/tables.rs` | typing in the cells of a drawn table |
| `src/print.rs` | a page printed into the terminal |
| `src/lists.rs` | what goes on by itself in lists, quotes and code |
| `src/comments.rs`, `src/field.rs` | comments beside the page, in the form of `ph view` |
| `src/disk.rs` | whole saves, words that are not saved, changes by others |
| `src/screen.rs`, `src/term.rs` | the terminal |

**Reading and editing are one program, in layers:** reading, Vim's normal mode, insert. Escape goes one back, and what is not saved stays. Every key of Vim works from reading. What goes up and down, searches, selects or copies stays in reading, a list in `App::read`, and all else leads to normal mode. The marks of Markdown show only in insert. A page that must not change refuses what would change it, with the rest of its command, in `App::refuse`.

**Comments are boxes in the page itself, under their line, and each is a row of its own** when one goes up or down. A comment is known by its words, and by its place or the words that it is about, since the page changes under it. While one is changed, what is typed stands in the file in its place, so there is never a second one.

**Diagrams come from `micro-mermaid`,** our own engine for them, taken at a commit by the Makefile.

**Other programs open it** with arguments and get files and one printed line back: comments, keys that end a page, comments that are only shown. It knows nothing of ph or the board. One that draws a screen of its own takes the library, `Reader` in `src/lib.rs`: keys and the mouse go in, pictures of rows come out.

**Safety.** A save goes into a file beside the page, which then takes its place. Words that are not saved are written to `~/.local/state/md-editor` before the key is on the screen, one file for each running program, with a lock that ends with it. That folder is for its owner only. A notes file is written over only if it could be read. One that nobody named has to be a plain file, since a link beside a stranger's page could lead anywhere.
