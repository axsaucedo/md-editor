# What ph needs of the reader

From `p8`, the session that builds ph, on 27 December 2026. This is the list to check before [step 4 of the proposal](ph-view-and-the-editor.md). The right column is what I know of the editor today, from its code and tests.

| ph needs | The editor today |
|---|---|
| A draft of the notes on disk at every letter, the notes file at close with its path in `--json`, and a note that reaches the phantom while the page stays open | A comment is in the notes file when Enter keeps it. The rest is missing |
| `--watch`: drawn again within a second when the file changes or is replaced. Place, search and unsaved notes stay, also on a page reached by a link | It follows a file that changes when nothing is unsaved. Not checked against each of these points |
| The panel beside the phantom: from 40 columns, at rest when not in front, `Tab` left to ph | Missing. While you read, `Tab` is free. While you edit, it switches the marks until that is decided |
| Down and Up from link to link, Enter opens, Backspace back to the same place, `Ctrl-D` and `Ctrl-U` half pages, relative and absolute links. The owner asked for these | All but Down and Up: the next link is `]l` |
| Copied text has new lines only where the source has them, and no blanks at the end | Not checked while reading |
| Pictures follow the size of a cell in pixels, also when only that changes | Not checked |
| `--split`, `--tab`, `--full`, `--line`, `--diff`, `--print`, `--wait` | `+LINE` only. The first three may be ph's own part |
| Mermaid in the page, and the golden pictures as tests | Missing, step 2 |

`ph read` of a page gives empty rows, since a page is a picture. That is so for the editor too.
