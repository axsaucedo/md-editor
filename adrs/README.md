# Architecture

The architecture as it is now, and the single source of truth. A change that alters a decision edits this file in the same change. Where it and the code disagree, the code wins and the file is fixed.

md-editor shows a Markdown file as a finished page in the terminal, to read, to comment on and to edit with Vim's keys. It is a program, `md-editor FILE`, and a library for programs that have a screen of their own.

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
| `src/picture.rs` | pictures and diagrams, and what is wider than the page |
| `src/tables.rs`, `src/lists.rs` | typing in the cells of a drawn table, and what goes on by itself in lists, quotes and code |
| `src/comments.rs`, `src/field.rs` | comments beside the page, and the field one types them in |
| `src/disk.rs` | whole saves, words that are not saved, changes by others |
| `src/screen.rs`, `src/term.rs` | the terminal |
| `src/print.rs` | a page printed into the terminal |
| `src/lib.rs` | `Reader`, the page for another program |

## Decisions

1. **The file is the only truth.** The engine holds its text as it is. The page is laid out from that text, and each letter on the page knows its byte in the file. Marks, front matter and comments of HTML are hidden or shown by the layout and never taken out of the text. So a save writes back what was read, with what was typed.
2. **The keys come from [rustvim](https://github.com/axsaucedo/rustvim), as a library.** It does what Neovim does for all but a few commands, and nothing has to be installed. The cost: a command that it lacks is lacking here. It is taken unchanged, at the commit that the `Makefile` names.
3. **The page is drawn here, with the type of the Mac.** Core Text gives real letters and italics. Only what has changed is laid out and drawn again, and it goes to the terminal as pictures. The cost: it runs on a Mac, in a terminal that shows pictures.
4. **It is a library too, since other programs show pages inside a screen of their own.** Such a program cannot give its terminal away for one part of its window. So `Reader` never touches the terminal: keys, the mouse and a size go in, pictures of rows, the last row and words for the clipboard come out, and the other program places them. It is the same `App` and the same page as in `md-editor`, so a page looks and answers the same everywhere, and there is no second viewer to keep in step. `Reader` only reads and comments. To edit, a program starts `md-editor`.
5. **It knows no program that uses it.** What such a program needs is an argument or a field of `With`: keys that close the page, a word for the last row, comments that are only shown, a command for a block of code. Back come files and one printed line.
6. **Reading and editing are one program, in layers:** reading, Vim's normal mode, insert. Escape goes one back, and what is not saved stays. What goes up and down, searches, selects or copies stays in reading, a list in `App::read`, and all else leads to normal mode. The marks of Markdown show only while one types. A page that must not change refuses what would change it, in `App::refuse`.
7. **Comments stand on the page, each under its words and as a row of its own.** They are kept in a text file beside the page and never in it, so that an agent can read them. A comment is known by its words and its place, since the page changes under it. While one is changed, what is typed stands in that file in its place, so nothing is lost and there is never a second one.
8. **Nothing that was typed gets lost.** A save goes into a file beside the page, which then takes its place. Words that are not saved are written to `~/.local/state/md-editor` before the key is on the screen, one file for each running program, with a lock that ends with it.
9. **Diagrams come from [micro-mermaid](https://github.com/axsaucedo/micro-mermaid)** as shapes with places, and are drawn here in the same type.

## What proves it

The checks in `tests/` start the built program, many of them on a terminal of their own, and look at the file, the comments and the screen after real keys. `make neovim` gives the same keys to Neovim and compares. `tests/looks/` holds the pictures that a page has to look like. `make test` runs all but the comparison, and `make lint` is clippy without a warning.
