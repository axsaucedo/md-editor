# md-editor

A Markdown editor for the terminal. The page looks finished while you edit it, and the keys are Vim's. The name is a working name.

![A page with a comment and a link](.github/adrs/001-markdown-editor/research/spikes/pictures/comment-and-link.png)

```sh
make run FILE=notes.md    # build it and open a file
make try                  # try it on a copy of a sample page
make install              # put md-editor into ~/.local/bin, then: md-editor notes.md
```

It runs in Ghostty and in ph inside Ghostty, on a Mac, because real type needs a terminal that shows pictures. kitty should work and nobody has tried it. It is built with Rust from what is on this Mac already, and downloads nothing.

## Keys

Vim's keys, from our own engine [rustvim](https://github.com/axsaucedo/rustvim). `:w`, `:q`, `:wq`, `:e!`, `/`, `:s`, macros, registers, marks and visual mode are as you know them. These are different or new:

| Key | What it does |
|---|---|
| `j` `k` | go by the rows you see. `:Rows` switches to whole lines, as in Vim |
| Enter | on a link opens it, on a selection writes a comment, on a comment changes it. An empty comment goes away |
| Backspace | goes back to the page that a link came from |
| `]l` `[l` | the next and the last link. `gx` opens one too |
| `]c` `[c` | the next and the last comment |
| `"+y` `"+p` | the clipboard of the Mac |
| Tab | in normal mode: the three ways to show the marks. In a list while typing: one step in, Shift+Tab one step out |
| Mouse | click on a link or a box of a task, drag to select, two clicks for a word, three for a line |

A list, a quote or a block of code goes on by itself when you press Enter or `o`, and an empty item ends it.

## Your files are safe

- A save is whole or not at all, and changes only what you changed.
- What you typed and did not save is kept in `~/.local/state/md-editor` with every key. After a crash or a closed pane, the next opening asks whether you want it.
- When somebody else writes the page while it is open, you see their text at once if you have changed nothing. If you have, `:w` stops, `:w!` writes over theirs and `:e!` takes theirs.
- Comments are in `notes.notes.txt` beside `notes.md`, as plain text with the line and the words they belong to, for an agent to read. The page itself is not touched.

## What it does not do yet

- Tables, diagrams and pictures show as their plain text. You can edit them.
- `:d`, `:g`, `Ctrl-A` and `Ctrl-X` are missing, and `Ctrl-O` sometimes lands beside the place where Vim goes. They are being added to rustvim.
- One page at a time, and no settings.

## Working on it

`make test` runs all checks and takes about three minutes. `make neovim` sends the same keys into Neovim and into this and compares the two. `make speed` measures from a key to the finished screen. Why it is as it is: [the decision record](.github/adrs/001-markdown-editor/adrs/ADR-001-one-page-on-our-own-engine.md) and [what we learned while building](.github/adrs/001-markdown-editor/learnings/first-version-learnings.md).
