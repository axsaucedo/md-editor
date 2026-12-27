# ph view and the editor: how they belong together

**Take option 1: they stay two programs, `e` in the reader opens the editor at the place you are reading, and `:q` brings you back.** It is the only option that cannot make your daily reading worse, it costs about 80 lines, and it leaves both other ways open.

You asked for this in [your notes of 27 December](../notes/ph-view-and-comments.txt). Nothing here is built.

## How far apart the two are by now

The trial copied two files from ph view on 25 December and wrote the rest anew. Counted today, in lines that are not empty and not a comment:

| | ph view | The editor trial | Still the same |
|---|---|---|---|
| All code | 2385 lines in 10 files | 2092 lines in 5 files | 599 |
| Colours for code, [code.rs](spikes/one-page/src/code.rs) | 77 | 77 | all |
| Talking to the terminal, [term.rs](spikes/one-page/src/term.rs) | 246 | 230 | 227 |
| Laying out and drawing the page | 721, in [md.rs](view/src/md.rs) and [page.rs](view/src/page.rs) | 902, in [page.rs](spikes/one-page/src/page.rs) | 174 |
| Keys and the screen | 856, in [pager.rs](view/src/pager.rs) and [main.rs](view/src/main.rs) | 623, in [main.rs](spikes/one-page/src/main.rs) | 121 |

So the roots are the same and the trunk is not. The two copied files are still almost as they were: 304 of their 307 lines. All else was written anew: of the editor's 1785 other lines, 295 are the same, about one in six. Most of those are short lines, such as a closing brace, that any two programs share. Only 50 of them have 12 letters or more. The reason is not neglect. ph view knows for each paragraph the line of the file where it starts. The editor knows for each letter its exact place in the file, and it can show and hide the marks. That is another way to hold a page, not a variant of the first.

They also move apart further each day: ph view changed by 339 new lines today alone.

**Only ph view can:** tables, Mermaid diagrams, pictures, the colours of your ph theme, links you follow and come back from, following a file as it changes, notes with `c`, printing a page as `cat` does, and 10 pictures that its tests compare.

**Only the editor can:** a cursor on a letter, the place of that letter in the file, the marks, Vim's keys, lists that go on, saving.

**Start and memory are alike,** measured on the same two pages:

| | ph view | The editor trial |
|---|---|---|
| 104 lines: first page, memory | 63 ms, 21 MB | 60 ms, 18 MB |
| 503 lines: first page, memory | 239 ms, 34 MB | 209 ms, 36 MB |

## Option 1: two programs, one key

**You see:** you read a page in ph view as today. You press `e`. The editor takes the place of the page, with the cursor at the top of what you were reading. You edit, `:w`, `:q`. The reader is back, shows the file as it is now, at the same place. `:q` without a change is the same as never having left.

**An agent asks you to edit:** it runs `ph view --edit plan.md`, which opens the editor at once over its pane. It waits as it does today. When you close, the same notes file appears, with your comments in it, and one new last line that says the page was edited and where a copy from before is. The agent compares the two.

**To build:** about 25 lines in ph view, about 25 in ph, a test and five lines in the skill for agents. In the editor: start at a line, about 10 lines. ph view can already hand its window to another program and take it back: that is in its code since today for `Tab`, in [term.rs](view/src/term.rs), and not in your build yet. ph view learns no more of the editor than "a command to run", so it still knows nothing of ph.

**To keep:** two drawers. A change of the look is made twice, and the 600 same lines stay copied.

**Lost:** the page jumps a little when you press `e`. A table turns into its plain text, a diagram into its source. Your comments in the editor look like those in the reader only if we keep them so by hand.

**For the first version:** nothing changes in the [proposal](../plan/proposed-plan.md). It gets one small addition, the start at a line.

## Option 2: the reader becomes the editor

**You see:** `ph view` opens the editor, locked. Vim's keys move a cursor through the page. `i` asks once "edit this page?" and unlocks it. There is no jump, since it is one page.

**An agent asks you to edit:** the same command, opened unlocked.

**To build:** the editor has to learn all that only ph view can, in its own way of holding a page: about 1400 lines, which takes it from 2400 to about 4000. Then 2900 lines of ph view and its 970 lines of tests go, or are rewritten.

**To keep:** one program. The least in the end.

**Lost:** the reader's keys. Today `space`, `b`, `d`, `c`, `y` and `q` page, note, copy and close. In Vim they mean other things, so either reading changes under your hands or it is not Vim. And the risk: ph is about to be public, you read in ph view every day, and it would then stand on a trial that is one day old. How a table or a diagram is edited in place is not solved by anybody yet.

**For the first version:** it becomes three times the work, and you said you want it during the day already.

## Option 3: one shared drawer, two small programs

**You see:** the same as option 1, without the jump: both draw the same page, so `e` only adds a cursor.

**To build:** the drawer has to be the editor's, since only that one knows the place of each letter. It then learns tables, diagrams, pictures and themes, as in option 2, and gets a boundary that two programs in two repositories rely on. About the work of option 2, without the fight over keys.

**To keep:** three parts in place of two. A change of the look is made once.

**Lost:** speed of change now. Both sides change every day, and each change would have to fit the other.

**For the first version:** it waits for the drawer.

## Option 4: option 1, and the editor can be locked

Option 1, and the editor gets a switch `--read`, about 20 lines: nothing can be changed, comments work. ph already lets a program of your choice open a kind of file, so you could tell it to open Markdown in the locked editor for a day and see whether you miss the reader. No code in ph changes for that. This is how option 1 grows into option 2 if you want it, at your pace.

## Side by side

| | 1: two, one key | 2: reader is the editor | 3: shared drawer | 4: 1 with a lock |
|---|---|---|---|---|
| New lines | about 80 | about 1400 | about 1400 | about 100 |
| Daily reading | untouched | replaced | redrawn | untouched |
| Jump on `e` | yes | no | no | yes |
| Look changed in | two places | one | one | two |
| First version | as proposed | much later | later | as proposed |
| Grows into | 4, then 2 or 3 | nothing, it is the end | 2 | 2 or 3 |

**When to think again:** when tables come into the editor. That is the moment where the copy would grow by hundreds of lines, and where a shared drawer pays.

## Three things that hold for every option

- **What the agent gets back.** Today: a file with each note, its line and the text it is about, or `no notes`, or `closed early`. After an edit it also needs to know that the page changed. I propose one more line in that file and a copy of the page from before. Without it the agent has only git, and not every file is in git.
- **An agent rewrites the file while you edit it.** The trial refuses to save over it, and the proposal adds `:e!` to take the new one. Simplest on top: the skill tells agents not to write a page while it is open for you. No lock.
- **ph view knows nothing of ph.** Options 1 and 4 keep that. In 2 and 3 the editor and the drawer must keep it in its place.

## What I ran, what I only read, and what nobody knows

- **Ran:** the count, with [count.py](spikes/ph-view-and-the-editor/count.py). It leaves out empty lines and comments, and puts each pair of files through `diff`: "the same" is what `diff` does not mark as changed. A first count took only lines of 12 letters or more, and gave 350 in place of 599. That was too low for the copied files. And start and memory, with [measure.py](spikes/ph-view-and-the-editor/measure.py): each program 7 times through a stand-in for Ghostty, the middle value. The time is until the last piece of the first page is sent. The Mac was very busy, so the times are too high for both. ph view was your installed build of 26 December, the editor the trial of today.
- **Asked:** the session that owns ph view. Nothing planned there collides with an `e` that hands the window to an editor: no move of its drawer into a part of its own, and no cursor in the page. `Tab` is taken. A change to how a selection is copied is in work there this hour, so the `e` is built after that lands.
- **Read only:** ph view's code and decisions, how ph opens it and waits, the trial and its proposal. All numbers of lines to build are worked out from that, not measured.
- **Nobody knows:** how the jump on `e` feels. Whether you can read all day with Vim's keys. Whether `e` is free in your hands: it is free in ph view's code.