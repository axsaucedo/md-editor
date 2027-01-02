# phantom-markdown

A Markdown editor for the terminal. The page looks finished while you edit it, and the keys are Vim's.

![A page with a table, tasks and a diagram is read with j and Tab, a paragraph gets a comment, i shows the marks of Markdown while a word is changed, and after Escape the page looks finished again and :w saves it](docs/film.webp)

It needs a Mac with [Ghostty](https://ghostty.org), since real type needs a terminal that shows pictures, and [Rust](https://rustup.rs) and `git` to build it.

```sh
git clone https://github.com/axsaucedo/phantom-markdown && cd phantom-markdown
make setup                # once: fetches our two engines and the crates
make run FILE=notes.md    # build it and open a file
make try                  # try it on a copy of a sample page, which is about another project
make try-read             # the same, opened to read and comment
make install              # put phantom-markdown into ~/.local/bin, then: phantom-markdown notes.md
```

In Ghostty it also runs inside [ph](https://github.com/axsaucedo/phantom-factory), a program for many agent sessions in one terminal. kitty should work and nobody has tried it. Without a network it builds too, once cargo has the crates, with clones of [rustvim](https://github.com/axsaucedo/rustvim) and [micro-mermaid](https://github.com/axsaucedo/micro-mermaid) that you have already, if they hold the two commits that the [Makefile](Makefile) names: `make build VIM=/path/to/rustvim MERMAID=/path/to/micro-mermaid`.

## Keys

Vim's keys, from our own engine [rustvim](https://github.com/axsaucedo/rustvim). `:w`, `:q`, `:wq`, `:e!`, `/`, `:s`, `:d`, `:g`, `Ctrl-A`, macros, registers, marks and visual mode are as you know them. These are different or new:

| Key | What it does |
|---|---|
| `j` `k` | go by the rows you see. The row of a comment is one of them |
| `J` `K` | select line by line, down and up |
| `V` while you read | takes the whole paragraph or point of a list, `j` and `k` one more, and Enter comments on it |
| Enter | begins a comment on the line or on what is selected, and Enter again finishes it. A line can have several. Pictures and lines with links are commented on the same way |
| `C` | begins a comment on the whole page, which stands at its end. Vim's `C`, to change to the end of the line, is `c$` |
| Tab, Shift+Tab | the first link or picture at or after the line you are at, and the one before it, with a frame around it. In normal mode it counts from the cursor. The last row says where it leads, and Enter opens it. `:/ID` of Joplin opens `ID.md` |
| on the row of a comment | Enter edits it, `dd` deletes it |
| Escape in a comment | asks, and a second Escape deletes a new one and leaves an old one as it was. Any other key goes on typing |
| Backspace, `Ctrl-O` | goes back to where a link led away from, and `Ctrl-I` there again. `Ctrl-O` takes the jumps on the page first, as in Vim. Words that you have not written yet wait on their page, and `q` takes you to them |
| `]l` `[l` | the same as Tab and Shift+Tab, and so are Down and Up while you read |
| `Ctrl-D` `Ctrl-U` | half a window, by height: a tall picture is passed step by step |
| `]c` `[c` | the next and the last comment |
| `"+y` `"+p` | the clipboard of the Mac |
| Tab while typing in a list | one step in, Shift+Tab one step out |
| while typing in a table | Tab or `\|` goes to the next cell, Shift+Tab to the one before, Enter makes a new row, and Enter in an empty last row ends the table |
| `o` `O` `D` `C` in a table | a new row under or over this one, and delete or change to the end of the cell |
| Mouse | click on a link, a comment or the box of a task, drag to select, two clicks for a word, three for a line. While you read, two clicks comment on the line |

A list, a quote or a block of code goes on by itself when you press Enter or `o`, and an empty item ends it.

## Reading

The last row has the colours of the mode: purple, blue and red while you read, purple in normal mode, gold to orange while you type, orange to pink in a comment, and blue while you select.

`phantom-markdown -R notes.md` opens a page to read and comment, and with `-M` no key changes it: there one `q` closes, whatever stood before it. `j` and `k` go from paragraph to paragraph, and the view goes along when that comes within a third of its edge, Tab from link to link, two clicks on a line comment on it, and `q` closes. All of Vim's keys work from here: what goes sideways or changes something, such as `w` or `dd`, takes you to normal mode, and `i`, `a` or `o` to typing. Escape goes one step back, from typing to normal mode and from there to reading. The marks of Markdown show only while you type. A picture or a diagram has its source above it then, and that stays open for visual mode until you leave it. What is not saved stays, and `:w` saves from everywhere. With `-M` in place of `-R` no key changes the page: `dd` deletes a comment and nothing else, and `--edit "ph edit notes.md"` is what the bottom row then says to who tries. With `--run COMMAND` an `r` on a block for a shell hands that block to the command, which shows it and runs it. It has to be in view from its first line to its last, without characters that cannot be seen, and unchanged by others just before. A table or diagram that is wider than the page moves with the left and right arrow keys while you read, or with two fingers. What you drag over or copy with `y` while you read is in the clipboard, as words without their marks, and the last row says so.

A chart gets into a page as a picture. [phantom-charts](https://github.com/axsaucedo/phantom-charts) draws it from numbers in JSON, `charts --png bars.png --size 1000x356 < bars.json` with a width of 10 pixels for each column of the page, and `![what it says, with its main numbers](bars.png)` shows it, as in [this example](docs/charts/page.md). A page that is also read on a light ground, as on GitHub, needs `--ground "#0b0912"` too, since the letters are light.

`phantom-markdown --print notes.md` prints the page into the terminal, and `phantom-markdown` without a file says what else a program can ask for.

Front matter, the lines between two `---` at the top as Joplin writes them, is a small table at the top, with a key and its value in each row. In the editor it is text as soon as the cursor goes into it, with `k` or `gg`. On a page that has nothing else, `i` types below it. Comments of HTML, `<!-- ... -->`, are not shown while you read, and are text once the cursor goes into them. The search finds neither while you read.

Code and diffs open too, with `-R`, and are only to read: `git diff > tmp/a.diff && phantom-markdown -R tmp/a.diff`. A comment in a diff names the file that has changed and its line.

## Your files are safe

- A save is whole or not at all, and changes only what you changed. Only a file with two names (a hard link), or one in a folder that you may not write, is written in place, so a crash in that moment can leave half of it.
- What you typed and did not save is kept in `~/.local/state/phantom-markdown` with every key. After a crash or a closed pane, the next opening asks whether you want it.
- When somebody else writes the page while it is open, you see their text at once if you have changed nothing. If you have, `:w` stops, `:w!` writes over theirs and `:e!` takes theirs.
- Comments are in `notes.notes.txt` beside `notes.md`, as plain text with the line and the words they belong to, for an agent to read. Each letter is on the disk as you type it, and a comment that is cut off stays there as `(unfinished) ...`. The page itself is not touched.
- A page may come from a stranger. Links go outside only with `http`, `https` and `mailto`, or to a file that a viewer shows. A picture shows if it is in the folder of the page or below, and one from elsewhere once you open it like a link. A GIF plays while it is on the screen, and `phantom-markdown -M film.gif` shows one without a page. An SVG stands still, and the Mac's own `sips` draws it, which fetches nothing that the SVG names.

## What it does not do yet

- A table has no key for a new column yet. With the head in line 5 it is `:5s/$/ name |/` and `:6s/$/ - |/`.
- Words in a diagram cannot be searched or selected as drawn.
- One page at a time, and no settings.

## Working on it

`make test` runs the checks and takes some minutes, `make test-all` adds those against Neovim and runs every one to its end, `make slower OLD=origin/main NEW=HEAD` says whether a commit is slower than another, `make lint` runs clippy and ruff. `make neovim` sends the same keys into Neovim and into this and compares the two. `make speed` measures from a key to the finished screen. Why it is as it is: [the architecture](adrs/README.md) and [what we learned while building](.github/adrs/001-markdown-editor/learnings/first-version-learnings.md).

## Licence

[Apache 2.0](LICENSE). [NOTICE](NOTICE) names what comes from other projects.
