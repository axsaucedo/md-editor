# One reader for ph view, ph edit and the board

**Can it be done in a simple and coherent way? Yes, as long as it stays one program with one set of keys.** There is one page and one drawer. Reading is the editor with a lock, and you go through it in layers: `i` types, each Escape goes one layer back. The board is a list in front of the same reader. It becomes complicated as soon as one of the three has keys or a drawer of its own, so none has.

**What I leave out for that:** scrolling by pixels, selecting words inside a drawn diagram, other keys than Vim's, and settings. Code, diffs and entries of the board are only to read. And it is still a program of about 5000 lines with its own drawer, so it is simple to use and not small.

```sh
make -C md-editor try-read PAGE=.github/adrs/001-markdown-editor/research/ph-view-and-the-editor.md
```

It opens a copy of this page, so nothing you do there changes it. From there these links show what is new. Down and Up go from one to the next, Enter or a click opens it, Backspace comes back:

- [A diff](../../../../tests/looks/change.diff) and [a file of code](../../../../src/lists.rs), with a comment on any line
- [Diagrams](../../../../tests/looks/diagrams.md) and [pictures](../../../../tests/looks/pictures.md)
- [Wide tables](../../../../tests/looks/tables.md): in a narrow pane they keep their columns, and the left and right arrow keys or two fingers move them

A page printed into the terminal, as `cat` does:

```sh
target/release/md-editor --print README.md
```

![Reading: only the mark at the far left says where you are](spikes/pictures/reading.png)

## Reading, normal, insert

Your idea, and it is built. The row at the bottom always says which one it is.

| You are | `i` | Escape |
|---|---|---|
| reading, where all of Vim's keys work too | types at once | stays |
| in normal mode, with all of Vim | types | goes to reading |
| typing | is a letter | goes to normal mode |

**What you have not saved stays when you go back to reading.** You read the page as it is now, `[+]` and "not written yet" stand at the bottom, and `:w` saves from there too. `q` does not close before that, and `:q!` closes without saving. Nothing is saved behind your back, and after a crash the next opening offers you the words.

Selecting with `v` is one more layer in Vim, so Escape leaves that first. From reading, a key that goes sideways or changes something takes you to normal mode, and there `j` and `k` go line by line until Escape. The marks of Markdown show only while you type.

## What is built in which order

| Step | State |
|---|---|
| Reading, comments, links, following a file that changes, tables | **in the trial** |
| 1. Code and diffs, with a comment on any line of them. The colours of your theme | **in the trial** |
| 2. Pictures and diagrams, with our own diagram engine as it is | **in the trial** |
| 3. A page printed into the terminal, as `cat` does | **in the trial** |
| [What ph needs](what-ph-needs-of-the-reader.md) | **the part of the reader is built,** the rest is in ph |
| 4. `ph view` and `ph edit` start this program, and the old one is deleted | you said yes. Next, with p8 |
| 5. The board opens its entries in it, and its own copy is deleted | next, with phantom-board |

A showcase of diffs in our own colours comes later, as you said.

**What is thrown away:** all of `ph view` as it is today, 2887 lines, and the copy of it in the board, about 1460 lines. There is no setting that brings the old one back.

## One way for each thing

The same keys everywhere: in `ph view`, in `ph edit` and in an entry of the board.

| You want | You press |
|---|---|
| Move | `j` `k` and Vim's other keys, or the wheel. While you read, one step is a whole paragraph, item, row of a table or comment |
| Comment on the line | Enter. Click it twice with the mouse |
| Comment on some words or lines | `v`, or `J` and `K` for lines, then Enter. Or drag and Enter |
| Move something wide | the left and right arrow keys, or two fingers |
| Copy | drag, or `y` |
| Change a comment | go to its row and press Enter, or click it |
| Finish a comment | Enter. It turns blue, and you are on the next line |
| Remove a comment | `dd` on its row, or Escape twice while you type it |
| Next comment, next link | `]c`, and Down. While you edit, the next link is `]l` |
| Open a link or a picture, and come back | Tab to it and Enter, or a click, Backspace or `Ctrl-O` |
| Edit, and go back to reading | `i`, then Escape twice. `:w` saves |
| Close | `q`, and `:q` while you edit |

**Enter and not `c` for a comment,** although you liked `c` on the board: while you edit, `c` is Vim's "change", so it cannot mean the same everywhere. Enter can. **`i` and not `e` to edit,** since `e` is Vim's "end of the word", and `i` is what you press to type anyway.

## Which files, and which may be edited

| | `ph view FILE` | `ph edit MARKDOWN_FILE` |
|---|---|---|
| Markdown | the page | the page, open to edit |
| Code and other text | with its colours, comments too | says that it is for Markdown, and opens nothing |
| A diff | `ph view --diff REF`, comments too | no |
| HTML, pictures alone | open outside of ph, as today | no |

**`i` does nothing** in code, in diffs, in entries of the board, and in a file that you may not write. For any other page an agent can say so with `ph view --fixed`, for example when it goes on writing the page itself. **All other Markdown can be edited with `i`,** because you asked to go from reading to editing.

For an agent all stays one command and one file: `ph view` or `ph edit` prints the pane and the file for the notes, and that file appears when you close. It has your comments, and a line that says if you changed the page.

## The 2D engine, and what a text engine is

**Pages of text do not need the 2D engine, and I would take it out of all three.** It draws scenes: shapes, light and movement. For text it lacks what a page is made of: a text with several styles in it, italics, tables, and to know which letter you point at. It can be taught that, and I tried it for one paragraph. It was as fast after two changed lines, but took 120 MB in place of 14.

**A text engine** breaks words into lines, knows for each letter where it stands and which letter of the file it is, and draws only the lines that changed. **We have one already: it is in the editor,** about 1300 lines.

| | What it is for | |
|---|---|---|
| The drawer of the editor | Markdown and code, to read and to edit | **stays, for all three** |
| The drawer of `ph view`, and its copy in the board | The same, to read only: it knows from which line of the file a word is, and not from which letter, so it cannot edit | goes |
| `page-engine` | Web pages: it lays out HTML and CSS. It draws nothing yet, and knows no Markdown | goes on by itself, for HTML |
| `engine-2d` | The map of agents, the timeline, anything that moves | goes on by itself, for scenes |

**What we give up without it:** scrolling by pixels. A page moves by rows of the terminal.

## The board

The board stays a program of its own: the list, yes or no, and sending. An entry opens in the reader, in the same window, and cannot be edited. Your comments come back to the board as a file. The board's session agrees with this split. The reader can tell it which key ended the page and at which line, and shows comments that were sent in green. The change in the board is not built.

## What I ran, and what nobody knows

- **Ran:** all tests of the project, among them runs of random keys of Vim on pages that are only read, where nothing changed, ten pages compared with pictures that I looked at, and a click on a link inside a ph of my own, also with a hand that shakes. A key is on the screen in 5 ms for 95 of 100, in 650 lines and in 3100.
- **Your click that did nothing** was in the trial of the board, which has a reader of its own. In this one it works. Why it failed there is for phantom-board to find, or it goes away with step 5.
- **Not tried:** a real hand in your real window, kitty, and the panel beside the phantom.
- **Nobody knows:** how it feels to read in it for a day.
