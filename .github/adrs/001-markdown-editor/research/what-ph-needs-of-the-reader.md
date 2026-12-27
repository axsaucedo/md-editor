# What ph needs of the reader

From `p8`, the session that builds ph, on 27 December 2026. This is the list to check before [step 4 of the proposal](ph-view-and-the-editor.md).

| ph needs | The reader | What is left for ph |
|---|---|---|
| A draft of the notes on disk at every letter, the notes file at close, a note that reaches the phantom while the page stays open | A comment that is typed is in the notes file at every letter, as `(unfinished) ...`, and Enter finishes it. Only Escape twice deletes it. Tested: no way of closing the page loses it. The file is written whole and in the order of the page, so new words are not always at its end | The path in `--json`. The panel must compare comments and not read from an offset |
| `--watch` | Always on. Place, search and a comment that is being typed stay, also when the file is replaced and on a page behind a link. Tested | nothing |
| The panel beside the phantom | Works from 40 columns, with smaller margins. `--tab COMMAND` runs a command in place of the page at Tab, and the page comes back. The use of the processor while it is not in front is not measured | which command |
| Links by key, back to the same place, half pages | Built: Tab, Down, Up, Enter, Backspace, `Ctrl-D`, `Ctrl-U` | nothing |
| Copied text has the lines of the source, and no blanks at the end | Built and tested, for `y` and for a drag | nothing |
| Pictures follow the size of a cell in pixels | Tested | nothing |
| `--line`, `--print`, `--all` | `+LINE`, `--print`, `--print --all`, also from a pipe | nothing |
| `--split`, `--tab`, `--full`, `--diff REF` | not here | places are ph's. For a diff: write `git diff REF` into a `.diff` file and open that |
| Mermaid, and golden pictures as tests | Built: `tests/look.py` | nothing |

A file named with `--notes` stays when it is empty, so its name stays taken. Without `--notes` it goes away with the last comment.

Closed by a person, the program ends with 0. Ended by a signal or by a terminal that goes away, it ends with 1.

Words go into the clipboard through the terminal (OSC 52). They come from it through `pbpaste`, since terminals do not answer that question.

What is selected has the colour rgb 50,34,77, in the picture and in the cells behind its rows. That is fixed, so `--theme` has nothing for it.

The call: `md-editor -R FILE` for `ph view`, `-M` for a page that must not be edited, `md-editor FILE` for `ph edit`, each with `--notes FILE --theme A,B,C +LINE`.

The board adds `--sent FILE` for comments that are only shown, and `--ends y=yes,n=no,o=send` for keys that close the page. The key and the line are printed at the end, as `y 12`. Such a key is a letter in a comment, does nothing special while words are selected, and `n` is the next match while a search is lit.

The board uses the same reader as a library, `Reader` in `src/lib.rs`, since it moves its list and an entry on the screen at once.

`ph read` of a page gives empty rows, since a page is a picture.
