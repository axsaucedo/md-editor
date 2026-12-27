# Spike 1: one page in your hand

**Question:** does it feel right to edit the finished page with Vim's keys, when the marks show only where the cursor is?

**Open it** on a copy of a real page, the README of engine-2d with a few lines more:

```sh
make -C md-editor try
```

It needs Ghostty, or ph inside Ghostty. `PAGE=/whole/path/to/a.md` behind it opens a copy of another file. `:q!` leaves.

## The keys to try

- **`w` and `b` over a line** with a link, code and bold words. The marks come and go with the cursor.
- **`Tab`** switches to the marks of the whole paragraph, which is how VS Code does it. Which one is calmer?
- **`j` and `k`** go by the rows you see. **`Shift+Tab`** switches to the lines of the file, as Vim has it.
- **`cw` in a title.** It stays large while you type.
- **`o`** under a paragraph, in a list and in a code block, and **`dd`**, `u` and `.`. `dd` takes the whole paragraph, because it is one line in the file.

## How it works

The page is the text of the file with its marks hidden. Each letter knows its place in the file, so no second text has to be kept in step. The marks of titles, lists and quotes come up in the left margin and those of a code block in room that is kept for them, so nothing moves. The marks inside of a line push its text aside, as they do in VS Code. The keys are those of our own Vim engine, which is copied at a fixed commit and not changed. The drawing is borrowed from `ph view`, for this trial only.

## What was run

- **Random keys:** `check.py` typed 120 random commands in each of 540 runs, on six real pages and in three widths. Nothing fell over, the cursor never stood on something that is not shown, and its place on the page led back to the same letter in the file. Earlier rounds found two faults, an empty last line and an indented code block, and both are fixed. In the spaces before an indented code block a click can land one space beside. That is known and left.
- **Speed:** through a real terminal connection, half of the keys are drawn in under 3 ms, and 95 of 100 in about 6 ms, also on a page of 582 lines. The goal is 16 ms. What Ghostty needs to show the picture is not in that.
- **Pictures** of each kind of text, and a run in a hidden pane of ph: moving, typing and `:wq`. Nobody has looked at it in a visible Ghostty window yet.
- **Not checked:** whether each key does what Neovim does on this page. That is spike 3.

## What others do

`how-others-do-it.md` beside this folder has what the source of VS Code's editor, edamame and SilverBullet says. VS Code shows the marks of the whole paragraph, SilverBullet those of the one thing, so `Tab` compares two ways that are in use. edamame waits 120 ms before it shows marks, so that they do not flicker as you pass. Spike 1 does not wait. If it flickers for you, that is the first thing to add.

## What it does not do

- A new line right below a paragraph belongs to that paragraph in Markdown. It has a row of its own while you are in the paragraph, and flows into it when you leave. An empty line between them keeps it apart.
- Tables and diagrams are shown as their plain text, and a picture as a link.
- While a macro is recorded, `j` and `k` go by the lines of the file.
