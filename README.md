# md-editor

A Markdown editor for the terminal. The page looks finished while you edit it, and the keys are Vim's. The name is a working name.

![A page with a comment and a link](.github/adrs/001-markdown-editor/research/spikes/pictures/reading.png)

```sh
make run FILE=notes.md    # build it and open a file
make try                  # try it on a copy of a sample page
make try-read             # the same, opened to read and comment
make install              # put md-editor into ~/.local/bin, then: md-editor notes.md
```

It runs in Ghostty and in ph inside Ghostty, on a Mac, because real type needs a terminal that shows pictures. kitty should work and nobody has tried it. It is built with Rust from what is on this Mac already, and downloads nothing.

## Keys

Vim's keys, from our own engine [rustvim](https://github.com/axsaucedo/rustvim). `:w`, `:q`, `:wq`, `:e!`, `/`, `:s`, macros, registers, marks and visual mode are as you know them. These are different or new:

| Key | What it does |
|---|---|
| `j` `k` | go by the rows you see |
| Enter | writes a comment on the line or on what is selected, or changes the one that is there. Escape keeps it too. An empty comment goes away with Enter, and `Ctrl-U` empties it. On a link it opens that |
| Backspace | goes back to the page that a link came from |
| `]l` `[l` | the next and the last link, and Down and Up while you read |
| `]c` `[c` | the next and the last comment |
| `"+y` `"+p` | the clipboard of the Mac |
| Tab | in normal mode: the three ways to show the marks. In a list while typing: one step in, Shift+Tab one step out |
| Mouse | click on a link, a comment or the box of a task, drag to select, two clicks for a word, three for a line |

A list, a quote or a block of code goes on by itself when you press Enter or `o`, and an empty item ends it.

## Reading

`md-editor -R notes.md` opens a page to read and comment. `j` and `k` go from paragraph to paragraph, Down and Up from link to link, two clicks on a line comment on it, and `q` closes. No key changes the page. `i` goes straight to typing, Escape goes to normal mode and one more Escape back to reading. What is not saved stays, and `:w` saves from there too. With `-M` in place of `-R` it stays only to read. A table or diagram that is wider than the page moves with the left and right arrow keys or two fingers. What you drag over or copy with `y` is in the clipboard.

`md-editor --print notes.md` prints the page into the terminal, and `md-editor` without a file says what else a program can ask for.

Code and diffs open too, with `-R`, and are only to read: `git diff > tmp/a.diff && md-editor -R tmp/a.diff`. A comment in a diff names the file that has changed and its line.

## Your files are safe

- A save is whole or not at all, and changes only what you changed.
- What you typed and did not save is kept in `~/.local/state/md-editor` with every key. After a crash or a closed pane, the next opening asks whether you want it.
- When somebody else writes the page while it is open, you see their text at once if you have changed nothing. If you have, `:w` stops, `:w!` writes over theirs and `:e!` takes theirs.
- Comments are in `notes.notes.txt` beside `notes.md`, as plain text with the line and the words they belong to, for an agent to read. Each letter is on the disk as you type it, and a comment that is cut off stays there as `(unfinished) ...`. The page itself is not touched.

## What it does not do yet

- Pictures, tables and Mermaid diagrams turn into their text while the cursor is in them. Words in a diagram cannot be searched or selected as drawn.
- `:d`, `:g`, `Ctrl-A` and `Ctrl-X` are missing, and `Ctrl-O` sometimes lands beside the place where Vim goes. They are being added to rustvim.
- One page at a time, and no settings.

## Working on it

`make test` runs all checks and takes about four minutes. `make neovim` sends the same keys into Neovim and into this and compares the two. `make speed` measures from a key to the finished screen. Why it is as it is: [the decision record](.github/adrs/001-markdown-editor/adrs/ADR-001-one-page-on-our-own-engine.md) and [what we learned while building](.github/adrs/001-markdown-editor/learnings/first-version-learnings.md).
