# ph view and the editor: how they belong together

**Yes: the editor, opened so that nothing can be changed, can replace ph view completely. Not today: about 700 lines are missing, and tables are the first that count.** Until they are there, ph view stays what opens a page, and the day of the change is one line of settings that you can take back.

This is another recommendation than my first one, which was "two programs and one key". Three things changed it. The trial now has comments in ph view's form, and links are being built. You lean towards one program. And my main reason against it was wrong: I said the reader's keys fight with Vim's. In a page that cannot be changed they do not, since `c`, `d` and `q` have nothing to change there.

You asked this in [your notes of 27 December](../notes/ph-view-and-comments.txt). Nothing here is built.

## What is missing until then

The lines are worked out from what each takes in ph view today, not measured.

| What ph view can | In the editor today | Lines to add |
|---|---|---|
| Comments, in a file an agent reads | In the trial: mouse or `v` and `V`, Enter, `]c` | none |
| Links, to another page and back | Being built now | none after that |
| A lock: nothing can be changed, and `i` asks before it opens | No | about 40, with the keys below |
| Follow a file as an agent changes it | No. It only refuses to save over it | about 60 |
| The colours of your ph theme, and start at a line | No | about 30 |
| Tables | Shown as their plain text | about 150 |
| Pictures | Shown as a link | about 35 |
| Mermaid diagrams | Shown as their source | about 260, and our own small diagram engine as it is |
| Print a page as `cat` does | No | about 120 |
| Hand the window to another program, for the phantom's panel, and the look of a selection in ph | No | about 50 |
| Its tests: 14 pictures, 974 lines, and 23 workflows of ph that use it | Other tests | not counted, perhaps as much again |

**The keys, in a locked page.** `c` comments, as in ph view. `q` closes. `space`, `d` and `u` go a page and half a page. `y` copies, `/` searches, as in both today. Only `b` changes: it stays Vim's "a word back", and `Ctrl-B` is a page back. Once you unlock with `i`, all keys are Vim's again.

**A table in a page you edit** is the open question. The simplest rule: it is drawn as a table, and turns into its text while the cursor is in it, as the marks do. Nobody has tried it.

## The order of steps

1. **The first version, with comments and links.** Approved, and being built.
2. **The lock and its keys, following a file, the theme.** About 130 lines. From here you can open a page without tables locked, and an agent can ask for either.
3. **Tables,** then pictures. About 185 lines. From here ph can open Markdown in the editor: ph already lets a program of your choice open a kind of file, so this is one line of settings and no code in ph. ph view stays installed. One line back if you miss something.
4. **Diagrams, print, the rest.** About 430 lines.
5. **You read in it for a week.** Then ph view's 2869 lines and its tests go, and ph ships the editor.

**What I would not build now:** the `e` key in ph view from my first recommendation. It is about 50 lines in ph that step 3 throws away. If tables take longer than a week or two, it is the fallback.

**What to watch:** ph is about to be public. Until step 5 it ships ph view as today, so nothing gets worse for anybody. After it, ph depends on the editor and on our Vim engine, which must be published first.

## How far apart the two are by now

The trial copied two files from ph view on 25 December and wrote the rest anew. Counted with `diff`, without empty lines and comments:

| | ph view | The editor trial | Still the same |
|---|---|---|---|
| All code | 2385 lines | 2092 lines | 599 |
| Colours for code, [code.rs](spikes/one-page/src/code.rs) | 77 | 77 | 77 |
| Talking to the terminal, [term.rs](spikes/one-page/src/term.rs) | 246 | 230 | 227 |
| Laying out and drawing the page, [page.rs](spikes/one-page/src/page.rs) against [md.rs](view/src/md.rs) | 721 | 902 | 174 |
| Keys and the screen, [main.rs](spikes/one-page/src/main.rs) against [pager.rs](view/src/pager.rs) | 856 | 623 | 121 |

The two copied files are still almost as they were. All else is written anew: of what is the same there, most are short lines such as a closing brace. ph view knows for each paragraph the line where it starts. The editor knows for each letter its place in the file. That is why one cannot be merged into the other, and why the one that stays has to be the editor.

**Start and memory are alike:** 63 ms and 21 MB for ph view against 60 ms and 18 MB for the trial on 104 lines, and 239 ms and 34 MB against 209 ms and 36 MB on 503 lines.

## The other ways, in short

| | Two programs, `e` between them | The reader becomes the locked editor | One shared drawer, two programs |
|---|---|---|---|
| New lines | about 80 | about 700 | about 700, and a boundary to keep |
| Daily reading | untouched | untouched until you switch | redrawn at once |
| A jump when you start to edit | yes | no | no |
| The look is changed in | two places | one | one |
| Left to keep | 5000 lines, two programs | about 3500, one | three parts |

The shared drawer brings what one program brings, with more parts. I would not take it.

## Three things that hold either way

- **What the agent gets back.** Today a file with each note, its line and the text it is about, or `no notes`. After an edit it also needs to know that the page changed. I propose one more line in that file, and a copy of the page from before.
- **An agent rewrites the file while you have it open.** Locked, the page follows the file. Unlocked with changes of yours, it refuses to save over it and `:e!` takes the new one. The skill tells agents not to write a page that is open for editing.
- **ph view knows nothing of ph,** and the editor must not either. It gets a file, a line, colours and where the notes go, as ph view does.

## What I ran, what I only read, and what nobody knows

- **Ran:** the count, with [count.py](spikes/ph-view-and-the-editor/count.py). Start and memory, with [measure.py](spikes/ph-view-and-the-editor/measure.py): each program 7 times through a stand-in for Ghostty, the middle value, on a very busy Mac, so both times are too high. ph view was your installed build of 26 December, the editor the trial before comments.
- **Asked:** the session that owns ph view. Nothing planned there collides.
- **Read only:** ph view's code and decisions, how ph opens it and waits, and the trial with comments, which is not committed yet. All lines to build are worked out from reading.
- **Nobody knows:** whether you can read all day with a cursor in the page. How a table feels that opens into its text. What the tests cost to carry over.
