# ph view and the editor: how they belong together

**Two commands, and the names stay whatever program is behind them: `ph view FILE` is a page that cannot be changed, `ph edit FILE` is one that can.** Today ph view is behind the first and the editor behind the second. When the editor has tables, it can be behind both, and you and the agents notice nothing but one look. That answers your three wishes at once: ph view and ph edit, the locked editor in place of ph view, and links that work alike in both.

**Can the locked editor replace ph view completely?** Yes. Not today: about 700 lines are missing, and tables are the first that count.

Your words are in [the notes of 27 December](../notes/ph-view-and-comments.txt). Nothing here is built.

## The options

| | You see | Cost | Lost |
|---|---|---|---|
| **1. Two commands, one program later.** What I would take | `ph view` and `ph edit`, `e` goes from one to the other. Later no jump | About 85 lines now, about 700 when tables come | 35 of those lines, thrown away later |
| **2. Two programs for good** | The same, and the jump stays | About 85 lines | Each change of the look is made twice, for ever |
| **3. The editor replaces ph view now** | One page, locked or not | About 700 lines before you can use it for the day | Time, and tables and diagrams until they are built |
| **4. Two programs on one shared drawer** | As 1, without the jump | More than 3 | Three parts to keep in place of one, for the same look |

Option 1 begins as option 2 and ends as option 3, and you can stop at any step.

## What you see and press

The keys are the same before and after the change of program. That is the point of keeping the two names. Only `Enter` for a comment is new to ph view.

| You want | You press |
|---|---|
| Read a page | `ph view plan.md`, or an agent opens it for you |
| Comment | Select, then `Enter`. While the page is locked `c` does it too, as today. While you edit, `c` is Vim's "change" |
| Start to edit what you read | `e`. The cursor is where you were reading |
| Save, and go back to reading | `:w`, then `:q`. The page shows what you saved |
| Close | `q` |
| Edit from the start | `ph edit plan.md`. `:q` closes |
| Follow a link, and come back | Enter or a click on it, Backspace. To another Markdown page too. The same in both |

**Behind it, now:** `e` hands the window to the editor, and `:q` gives it back to ph view. ph view can do that since today, for `Tab`. You see a small jump: a table turns into its text.

**Behind it, later:** it is one program. `e` unlocks the page and `:q` locks it again. No jump.

**When locked,** the reader's keys are free, since nothing can be changed: `c` comments, `q` closes, `space`, `d` and `u` page. Only `b` stays Vim's "a word back", with `Ctrl-B` for a page back.

## What an agent does

```sh
ph edit docs/plan.md --json     # prints {"pane":"p7","notes":"/path/notes/plan-1.txt"}
ph wait p7 --state closed
```

The same two lines as for `ph view` today, so an agent learns nothing new. When you close, the notes file appears:

```
docs/plan.md:14: too long, cut this in two
    > The daemon owns every pane, and so
edited: /path/notes/plan-1-before.md
```

Your comments are in ph view's form, which the trial writes already. The last line is new: it says that you changed the page, and where a copy from before is. The agent compares the two. Without it the agent has only git, and not every file is in git. `no notes` and `closed early` stay as they are. The same line appears after `ph view` if you pressed `e` there.

**An agent rewrites the file while you have it open.** A page you only read follows the file. One you changed refuses to save over it, and `:e!` takes the new one. The skill tells agents not to write a page they opened for editing.

## What it costs, and the order

Worked out from reading the code, not measured.

1. **The first version, with comments and links.** Approved, being built.
2. **`ph edit`.** About 50 lines in ph, with the copy from before, a test and six lines in the skill. ph learns of the editor what it knows of ph view: a program, a file, a line, where the notes go.
3. **`e` in ph view.** About 35 lines. This is the only part that is thrown away later. It is what you asked for first, "move from a viewer to an editable", so I would build it.
4. **The editor learns what only ph view can:**

| | Lines |
|---|---|
| The lock, and the reader's keys in it | about 40 |
| Follow a file as it changes | about 60 |
| The colours of your ph theme | about 20 |
| Tables | about 150 |
| Pictures | about 35 |
| Mermaid diagrams, with our own small diagram engine as it is | about 260 |
| Print a page as `cat` does | about 120 |
| The phantom's panel, and the look of a selection in ph | about 50 |
| ph view's tests: 14 pictures, 974 lines, 23 workflows of ph | not counted |

5. **The change of program,** when tables and pictures are there. `ph view` starts the editor locked. ph view stays installed, and one setting brings it back. Diagrams and print can come before or after, as you miss them.
6. **You read in it for a week.** Then ph view's 2869 lines go.

**A table in a page you edit** is the open question. The simplest rule: it is drawn as a table, and turns into its text while the cursor is in it, as the marks do. Nobody has tried it.

**ph is about to be public.** Until step 5 it ships ph view as today, so nothing gets worse. After it, ph depends on the editor and on our Vim engine, which must be published first.

## Why the one that stays is the editor

The trial copied two files from ph view on 25 December and wrote the rest anew. Counted with `diff`, without empty lines and comments:

| | ph view | The trial | The same |
|---|---|---|---|
| All code | 2385 | 2092 | 599 |
| The two copied files, [code.rs](spikes/one-page/src/code.rs) and [term.rs](spikes/one-page/src/term.rs) | 323 | 307 | 304 |
| The page, [page.rs](spikes/one-page/src/page.rs) against [md.rs](view/src/md.rs) | 721 | 902 | 174 |
| Keys and the screen, [main.rs](spikes/one-page/src/main.rs) against [pager.rs](view/src/pager.rs) | 856 | 623 | 121 |

ph view knows for each paragraph the line where it starts. The editor knows for each letter its place in the file. So the reader cannot learn to edit, and the editor can learn to read. Start and memory are alike: 63 ms and 21 MB against 60 ms and 18 MB on 104 lines, 239 ms and 34 MB against 209 ms and 36 MB on 503 lines.

## What I ran, what I only read, and what nobody knows

- **Ran:** the count, with [count.py](spikes/ph-view-and-the-editor/count.py). Start and memory, with [measure.py](spikes/ph-view-and-the-editor/measure.py): 7 starts each through a stand-in for Ghostty, the middle value, on a very busy Mac, so both times are too high. ph view was your installed build of 26 December, the editor the trial before comments.
- **Asked:** the session that owns ph view. Nothing planned there collides with `e`. `Tab` is taken.
- **Read only:** ph view's code and decisions, how ph opens it and waits, and the trial with comments, which is not committed yet. I have not seen the links of the trial.
- **Nobody knows:** whether you can read all day with a cursor in the page. How a table feels that opens into its text. What the tests cost to carry over. Whether `ph edit` is a name that is free: I found no such command in ph.
