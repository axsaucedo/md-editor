# How the three spikes came out

**All three passed, and together they give one clear way to build the editor:** the page of spike 1, our own Vim engine behind it, and its own small drawer. Neovim agrees with it on almost every key. What does not agree is listed below, and it is short.

Try it, on a copy of a real page:

```sh
make -C md-editor try
```

![The page while the cursor is on a title](spikes/pictures/one-page.png)

## Spike 1: one page in your hand

**Tried:** a finished page that you edit with Vim's keys, where the marks show only where the cursor is.

**Came out:** you called it a strong foundation. Since then it is polished:

- **Lists go on by themselves.** `o` and Enter make the next item. A number counts on, a task gives an empty box, and a quote goes on. Enter on an empty item ends the list, or goes one step out in an inner one.
- **`Tab` and `Shift+Tab` while you type** move an item in and out, with all that is under it.
- **A click on a box** ticks the task. A new block of code gets its closing line.
- **The view:** `zz`, `zt`, `zb`, `Ctrl-E`, `Ctrl-Y`, `H`, `M` and `L` work, the wheel moves the page and not the cursor, and matches of a search light up.
- **The look:** a selection covers whole lines without gaps, task boxes have one size, and nothing changes its letters when the cursor comes near.
- **Saving:** `:w` stops if the file has changed on the disk meanwhile.

![A new item that began by itself](spikes/pictures/list-goes-on.png)

**The numbers:** 95 of 100 keys are drawn within 5 ms, also on a page of 592 lines. The goal was 16 ms. It takes about 12 MB of memory.

**Surprised me:** the simple idea held. The page is the text of the file with its marks hidden, so nothing has to be translated back and forth, and Vim needs no rules of its own.

## The two ways to show the marks

![The same paragraph in both ways](spikes/pictures/marks-both.png)

The trial has both. **`Tab` switches, and the name of the one that is on stands at the bottom of the screen.**

**I recommend "one at a time".** The page keeps still more often. I went down six real pages with `j` and counted how often the text below moved: 6 times in 570 steps with one at a time, and 22 times in 544 with the whole paragraph. Word by word the two are alike, 8 and 6 times in 1298 steps.

## Spike 2: the same paragraph on engine-2d

**Tried:** the same paragraph, cursor and marks on engine-2d, and both timed in the same way.

**Came out:** stay with the drawer of spike 1.

| | Spike 1 | engine-2d | engine-2d, two lines changed |
|---|---|---|---|
| Half of the keys, long page | 2.9 ms | 10.3 ms | 2.9 ms |
| 95 of 100 keys | 4.7 ms | 20.9 ms | 5.9 ms |
| Memory | 11 to 14 MB | 121 to 124 MB | 121 to 126 MB |
| Italics | Yes | No | No |
| Our Vim engine | In the same program | Cannot be reached from its scripts | The same |

![Both, one above the other](spikes/pictures/engine-2d-both.png)

**Surprised me:** engine-2d is not slow. It waits for its next beat of 60 a second after a key. Two lines mend that, but the rest of the table stays.

**It would give** a cursor that glides. That may be possible in our own drawer too. Nobody has tried it.

## Spike 3: is it really Vim?

**Tried:** the same keys into Neovim and into ours, on six real pages. After each key the text, the mode and the place of the cursor had to be the same.

**Came out:** yes. In 180 runs, 12989 keys gave the same.

| Commands | Different ones | The same | Not the same |
|---|---|---|---|
| Moving | 53 | 1534 times | 3 times, all `Ctrl-O` |
| Changing | 51 | 1211 times | 9 times, 8 of them `Ctrl-A` and `Ctrl-X` |
| Typing | 13 | 514 times | never |
| Copying and pasting | 18 | 532 times | never |
| Selecting | 20 | 498 times | never |
| Searching and `:` | 11 | 317 times | 55 times, all `:d` and `:g` |
| Macros | 3 | 189 times | never |

**Where they part:**

- **Four commands are missing** in our Vim engine: `:d`, `:g`, `Ctrl-A` and `Ctrl-X`. The ninth change is a `u` right after a `Ctrl-A`.
- **`Ctrl-O`** went to another place in 3 of 24 cases, each time after lines had been deleted. That is a fault to mend.
- **On purpose:** `o` and Enter in lists, `Tab` as described above, and `j` and `k`, which go by the rows you see. `:Rows` gives Vim's own way, and with that the test was run.
- **Not compared:** keys that depend on the size of the window, such as `Ctrl-D` and `zz`, and commands that are not in the list of the test.

**Surprised me:** Neovim sets four blanks as one step of indent for Markdown. Our engine had eight and tabs, which turns a paragraph into code. The trial has Neovim's way.

## What I left out of the lists

VS Code and Obsidian do more. These I left out for now:

- **Later numbers in the file do not change** when you put an item between two others. The page counts them right all the same.
- **`>>` stays Vim's:** one line, four blanks, without what is under it.
- **Closing brackets and stars by itself,** as they get in the way of Vim's keys.
- **Making a link by pasting an address,** opening a link, moving an item up and down, and selecting with the mouse.

## What it means

**Build it on spike 1.** What has to be decided next, in one short proposal: that the project takes our Vim engine and has a drawer of its own, and what the first version holds. Then the plan.

The engine would have to learn: the four commands, the `Ctrl-O` fault, an indent that can be set, and where a search matches. Two of these are in a small patch beside the trial already.

## What was run, and what nobody has checked

- **Run:** 36 cases for the lists, eight with a real terminal connection for the mouse, pasting and saving, and random keys, 240 runs of 120 commands, without a crash and never with the cursor on something hidden. The Mac was busy in all of it.
- **Read only:** what VS Code and other editors do, from their source. What Obsidian does is from memory and not checked, since its source is closed.
- **Nobody has checked** what Ghostty needs to show a picture, nor how the polished page feels in a window. That is yours.
