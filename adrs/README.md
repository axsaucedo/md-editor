# Architecture

The architecture as it is now, and the single source of truth. A change that alters a decision edits this file in the same change. Where it and the code disagree, the code wins and the file is fixed.

phantom-markdown shows a Markdown file as a finished page in the terminal, to read, to comment on and to edit with Vim's keys. It is a program, `phantom-markdown FILE`, and a library for programs that have a screen of their own.

```mermaid
flowchart LR
    keys([Keys and mouse]) --> app["One open page<br/>src/app.rs"]
    app <--> engine["Text and Vim's keys<br/>rustvim"]
    app <--> disk[("The file and<br/>its comments")]
    app --> page["Laid out page<br/>src/page.rs"]
    page --> strips["Pictures of rows"]
    strips --> term["The program:<br/>src/screen.rs"]
    strips --> reader["The library:<br/>Reader in src/lib.rs"]
```

| File | What is in it |
|---|---|
| `src/main.rs` | the arguments, and a run without a terminal for the tests |
| `src/app.rs` | one open page: cursor, view, modes, comments, links, the row at the bottom |
| `src/page.rs`, `src/code.rs` | Markdown to a laid out page, and colours for code |
| `src/picture.rs` | pictures, also GIFs and SVGs on the Mac, diagrams, and what is wider than the page |
| `src/tables.rs`, `src/lists.rs` | typing in the cells of a drawn table, and what goes on by itself in lists, quotes and code |
| `src/comments.rs`, `src/field.rs` | comments beside the page, and the field one types them in |
| `src/disk.rs` | whole saves, words that are not saved, changes by others |
| `src/screen.rs`, `src/term.rs` | the terminal |
| `src/apple.rs` | letters and drawing by Core Text and Core Graphics, built only on the Mac |
| `src/skia.rs` | the same by Skia, built only with `--features skia`: the one way on Linux, a trial beside today's way on the Mac |
| `src/print.rs` | a page printed into the terminal |
| `src/lib.rs` | `Reader`, the page for another program |

## Decisions

1. **The file is the only truth.** The engine holds its text as it is. The page is laid out from that text, and each letter on the page knows its byte in the file. Marks, front matter and comments of HTML are hidden or shown by the layout and never taken out of the text. Front matter that nobody edits is drawn as a small table, which is only to be looked at: no letter of it has a place in the file, and the cursor goes past it. So a save writes back what was read, with what was typed.
2. **The keys come from [rustvim](https://github.com/axsaucedo/rustvim), as a library.** It does what Neovim does for all but a few commands, and nothing has to be installed. The cost: a command that it lacks is lacking here. It is taken unchanged, at the commit that the `Makefile` names.
3. **The page is drawn here, with the type of the Mac.** Core Text gives real letters and italics. On Linux Skia does the same with free fonts, which is a trial: `MD_FONTS` names their folder, and `tests/on_linux.py` fetches them and lays both systems side by side. Only what has changed is laid out and drawn again, and it goes to the terminal as pictures. When a page opens it is laid out to two screens below the view, and the rest between the keys. A key that may lead anywhere waits for that rest. No key while one reads goes over the whole page: places are looked up, the text is read again only when it changes, and what lies over the page is worked out once for all rows. A test holds a key on a page of 5,000 lines with 20 comments below 16 ms. Typing reads the text anew with each letter, so there it grows with the page: 10 ms at 5,000 lines. The cost: it runs on a Mac, in a terminal that shows pictures.
4. **It is a library too, since other programs show pages inside a screen of their own.** Such a program draws its own window and cannot hand the terminal over for one part of it. So `Reader` never touches the terminal, and the other program places what it gives. It is the same page and the same keys as in `phantom-markdown -M`, so a page looks and answers the same everywhere, and there is no second viewer to keep in step. `Reader` only reads and comments: a key that would change the page is refused, and the last row says how to edit it. For that the program starts `phantom-markdown`, which takes the whole terminal until it is closed.
5. **It knows no program that uses it.** Whatever is particular to one is given from outside: as arguments to `phantom-markdown`, or as `With`, the same wishes for `Reader`. They are the keys that close the page, words for the last row, comments that are only shown, and a command for a block of code.
6. **Reading and editing are one program, in layers:** reading, Vim's normal mode, insert. Escape goes one back, and what is not saved stays. What goes up and down, searches, selects or copies stays in reading, a list in `App::read`, and all else leads to normal mode. `C` comments on the whole page in both, as in ph's other pages, so Vim's own `C` is `c$`, which stays in its cell in a table. The marks of Markdown show only while one types. A page that must not change refuses what would change it, in `App::refuse`.
7. **Comments stand on the page, each under its words and as a row of its own.** One on the whole page stands at its end. They are kept in a text file beside the page and never in it, so that an agent can read them. A comment is known by its words and its place, since the page changes under it. While one is changed, what is typed stands in that file in its place, so nothing is lost and there is never a second one.
8. **Nothing that was typed gets lost.** A save goes into a file beside the page, which then takes its place. Words that are not saved are written to `~/.local/state/phantom-markdown` before the key is on the screen, one file for each running program, with a lock that ends with it. That folder is for its owner only. A notes file is written over only if it could be read. One that nobody named has to be a plain file, since a link beside a stranger's page could lead anywhere.
9. **Diagrams come from [micro-mermaid](https://github.com/axsaucedo/micro-mermaid)** as shapes with places, and are drawn here in the same type.

## For a program that uses it

| | `phantom-markdown` as a command | `Reader` as a library |
|---|---|---|
| It gets | the path of the page, `--notes` for the path of the comments, the wishes as arguments | the same paths, the line to begin at, the size in cells and pixels, `With`, then each key, click and `idle()` twice a second |
| It reads and writes | the page and the file of comments | the file of comments, and it reads the page |
| It gives | its own screen | `picture()`, RGBA pixels for some rows and as wide as the reader, `foot()`, the last row as text with colours, and `copied()`, words for the clipboard |
| How one knows that it is closed | it ends, and prints the key and the line if a key of `--ends` closed it | `key()` returns true, and `ended()` has the key and the line |
| Links and blocks of code | it follows and runs them itself | the same |

`sign()` is a number for what `picture()` would show: as long as it stays the same there is nothing to draw. `moves()` says how long until a GIF in view shows its next picture, and nothing without one: then `sign()` is asked again. A picture goes to the terminal in the way the program likes, as with the graphics protocol of kitty.

## What proves it

The checks in `tests/` start the built program, many of them on a terminal of their own, and look at the file, the comments and the screen after real keys. `make neovim` gives the same keys to Neovim and compares. `tests/looks/` holds the pictures that a page has to look like. `make test` runs all but the comparison, and `make lint` is clippy without a warning.
