# One reader for ph view, ph edit and the board

**One program, now.** `ph view` opens a page to read and comment, `ph edit` opens the same page to change it, and the board is a list in front of it. You move and comment alike in all three. The trial of it is ready: it is the Markdown editor with a lock.

```sh
make -C md-editor try-read
```

![Reading: the line you are at, and a comment under its line](spikes/pictures/reading.png)

It opens a copy of this page. `j` and `k` move, Enter comments, `i` edits, and Escape goes back to reading once you have saved with `:w`. A copy, so nothing you do there changes this page.

## Why not faster

**It can be faster, and I take that way.** The step in between is gone: no `e` in the old `ph view`, and no 35 lines that are thrown away later.

One reason holds against changing over this minute: `ph view` also shows code, diffs, pictures and diagrams, and the new one does not yet. Agents show you such pages every day, and they would be worse from one hour to the next.

## What is built in which order

| Step | Lines | State |
|---|---|---|
| Reading, comments under their line, links, following a file that changes | about 450 | **in the trial** |
| Tables. One turns into its text while you edit in it | about 150 | **in the trial** |
| 1. Code and diffs, with a comment on any line of them. The colours of your theme | about 90 | next |
| 2. Pictures and diagrams, with our own diagram engine as it is | about 300 | |
| 3. A page printed into the terminal, as `cat` does | about 120 | |
| Beside these: the panel next to the phantom, notes that arrive while the page is open, and the rest of [what ph needs](what-ph-needs-of-the-reader.md) | not estimated yet | before step 4 |
| 4. `ph view` and `ph edit` start this program, and the old one is deleted | about 50 in ph | needs p8 |
| 5. The board opens its entries in it, and its own copy is deleted | about 20 here | needs phantom-board |

The lines for what is not built are estimates from reading `ph view`. Each step can be used when it is there.

**What is thrown away:** all of `ph view` as it is today, 2887 lines, and the copy of it in the board, about 1460 lines. There is no setting that brings the old one back.

## One way for each thing

The same keys everywhere: in `ph view`, in `ph edit` and in an entry of the board.

| You want | You press |
|---|---|
| Move | `j` `k` and Vim's other keys, or the wheel. While you read, one step is a whole paragraph, item or row of a table |
| Comment on the line | Enter. Click it twice with the mouse |
| Comment on some words | `v` and Enter, or drag and Enter |
| Change a comment | Enter on its line, or click it |
| Remove a comment | Enter, `Ctrl-U`, Enter: an empty one is gone |
| Next comment, next link | `]c`, `]l`. You asked for Down and Up from link to link in `ph view`: they take the place of `]l` while you read, and this is not built yet |
| Open a link, and come back | Enter on it or a click, Backspace |
| Edit, and go back to reading | `i`, then `:w` and Escape |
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

The board stays a program of its own: the list, yes or no, and sending. An entry opens in the reader, in the same window, and cannot be edited. Your comments come back to the board as a file. The board's session agrees with this split. How `y`, `n` and sending work from inside an entry is still to be settled with it, and nothing of this step is built.

## What I would like you to say

1. **May step 4 replace `ph view` as soon as steps 1 to 3 and the list of what ph needs are done, and its tests pass?** Steps 1 to 3 come first and change only the trial.
2. **Do the marks of Markdown show only while you type?** That is what I would keep, since then nothing on the page moves until you type. The other two ways go, and `Tab` with them.

![A table while you edit in it](spikes/pictures/table-as-text.png)

## What I ran, and what nobody knows

- **Ran:** 200 runs of 150 commands of Vim each on pages that are only read. Nothing in them changed. The first runs found four ways around the lock, and they are closed. Moving, commenting, links, going to edit and back, all through a real terminal line. The numbers of the 2D engine are from [the second spike](spikes/engine-2d.md).
- **Only read, not run:** what `ph view` can do that this cannot, and the state of `page-engine`.
- **Nobody knows:** how it feels to read in it for a day, and how your real window shows it. I have seen its pictures and not your screen.
