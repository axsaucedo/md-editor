# Spike 1: one page in your hand

*The code of this spike is the program now: `src/` at the top of the repository, with its checks in `tests/`. `check.py` is `tests/random_keys.py` there, and `hands.py` is `tests/terminal.py`.*

**Question:** does it feel right to edit the finished page with Vim's keys, when the marks show only where the cursor is?

**Open it** on a copy of a real page, the README of engine-2d with a few lines more:

```sh
make -C md-editor try
```

It needs Ghostty, or ph inside Ghostty. `PAGE=/whole/path/to/a.md` behind it opens a copy of another file. `:q!` leaves.

## The keys to try

- **`w` and `b` over a line** with a link, code and bold words. The marks come and go with the cursor.
- **`Tab`** switches between one mark at a time and the marks of the whole paragraph. The name of the one that is on stands at the bottom.
- **`o` in a list, then `Tab` or `Shift+Tab`**, and Enter on an empty item. A click ticks the box of a task.
- **`cw` in a title.** It stays large while you type.
- **`/` with a word, `n`, `zz`, `V`, `dd`, `u` and `.`**. `j` and `k` go by the rows you see, and `:Rows` gives the lines of the file, as Vim has it.

## How it works

The page is the text of the file with its marks hidden. Each letter knows its place in the file, so no second text has to be kept in step. The marks of titles, lists and quotes come up in the left margin and those of a code block in room that is kept for them, so nothing moves. The marks inside of a line push its text aside, as they do in VS Code. The keys are those of our own Vim engine, copied at a fixed commit, with the small `engine.patch` for the indent of Markdown and for where a search matches. What goes on by itself in a list is typed into it as keys (`src/lists.rs`), so undo and `.` work on it. The drawing is borrowed from `ph view`, for this trial only.

## What was run

- **Random keys:** `check.py` typed 120 random commands in each of 240 runs, on six real pages and in three widths, with the last version. None was bad: nothing fell over, the cursor never stood on something that is not shown, and its place on the page led back to its place in the file. In the marks and spaces before a line it can be one place beside. That is known and left.
- **Lists:** `lists.py`, 36 cases with the text before, the keys and the text after.
- **By hand, through a real terminal connection:** `hands.py` clicks, turns the wheel, pastes and saves, in eight sessions.
- **Speed:** half of the keys are drawn within 3 ms and 95 of 100 within 5 ms, also on a page of 592 lines. What Ghostty needs to show the picture is not in that.
- **Against Neovim:** see `neovim.md`.

## What others do

`how-others-do-it.md` beside this folder has what the source of VS Code's editor, edamame and SilverBullet says. VS Code shows the marks of the whole paragraph, SilverBullet those of the one thing, so `Tab` compares two ways that are in use. edamame waits 120 ms before it shows marks, so that they do not flicker as you pass. Spike 1 does not wait, and what is below moves in about one step of a hundred with `j`.

## What it does not do

- A new line right below a paragraph belongs to that paragraph in Markdown. It has a row of its own while you are in the paragraph, and flows into it when you leave. An empty line between them keeps it apart.
- Tables and diagrams are shown as their plain text, and a picture as a link.
- While a macro is recorded, `j` and `k` go by the lines of the file.
