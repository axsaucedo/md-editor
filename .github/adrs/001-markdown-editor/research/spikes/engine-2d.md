# Spike 2: the same paragraph on engine-2d

**Question:** do we build the editor on engine-2d, or on the small drawer of spike 1?

**Answer: stay with the drawer of spike 1.** engine-2d can do it, and after a change of two lines it is fast enough. But it brings little that the editor needs, it takes ten times the memory, and our Vim engine cannot be reached from its scripts.

## The numbers

Both ran in the same test: a real terminal connection of 120 by 40 cells, 100 keys with 120 ms between them, which is fast typing. The clock starts when the key is written and stops when the last byte of the next whole picture has come. Each cell is "half of the keys / 95 of 100 / how many of 100 took over 16 ms". The long page is GETTING-STARTED.md of engine-2d, 592 lines.

| | Spike 1 | engine-2d as it is | engine-2d, two lines changed |
|---|---|---|---|
| Short page, typing | 2.5 / 4.0 ms / 0 | 10.2 / 18.6 ms / 17 | 2.2 / 4.8 ms / 0 |
| Short page, moving | 1.7 / 2.9 ms / 0 | 10.3 / 19.8 ms / 22 | 1.8 / 4.7 ms / 0 |
| Long page, typing | 2.9 / 4.7 ms / 1 | 10.3 / 20.9 ms / 20 | 2.9 / 5.9 ms / 0 |
| Long page, moving | 1.9 / 3.2 ms / 0 | 8.9 / 21.3 ms / 22 | 2.5 / 6.1 ms / 0 |
| Processor in 30 s at rest | 0.01 s | 0.05 s | 0.05 s |
| Processor for one key, long page | 1.6 ms | not measured | 3.5 ms, 8.4 with the gliding cursor |
| Memory, long page (`footprint`) | 11 to 14 MB | 121 to 124 MB | 121 to 126 MB |
| Memory, long page (`ps -o rss`) | 22 MB | 81 MB | 81 MB |
| Size of the program | 1.4 MB | 13.7 MB and 158 lines of script | the same |

**Not in these numbers:** what the terminal needs to read and show the picture. Both hand the pixels over as a file. Spike 1 sends only the strip of four rows that changed, about 1 MB. engine-2d sends the whole pane for every picture, about 10 MB here. Nobody measured what Ghostty does with that. The Mac was busy during all runs, with a load of 35 to 100. One key of spike 1 in 400 took 16.2 ms, and not in a second run.

## The picture

The same paragraph with the cursor on the link, and a part of it three times as large:

![both](pictures/engine-2d-both.png)

![close](pictures/engine-2d-close.png)

I looked at both, large. Both are sharp. Emoji and Japanese letters come out right in both. engine-2d has only two fonts, the rounded one of the system and its mono, so its letters are rounder and a little thinner, and it has no italics at all. The marks of the link show in both. That mine are not in mono is my choice and not the engine's.

## What engine-2d would have to learn

| | Is it there? | How it was done here |
|---|---|---|
| Styled text that wraps | No. A text has one style | In the script, on the engine's own texts and measures: words into rows, rows into pieces of one style. About 45 lines |
| Where each letter stands | Yes, for one line of one style | Enough as it is. 4 lines |
| Editing | No | In the script. 15 lines for these few keys |
| Scrolling | No | In the script: the page is one group that moves, and only what is in the pane is drawn. 6 lines |
| A key answered at once | No. **The engine must change** | Two lines, in a copy (`engine-2d/now.patch`) |
| Italics, another font | No. **The engine must change** | Read in its source, not tried |
| The last row and Ctrl C | The engine keeps both for itself | Read in its page, not tried |

So styled text is built on it and not around it. By the two rules of the proposal: as it is, engine-2d fails the 16 ms rule at typing pace. With the two lines it passes both.

## What engine-2d gives that spike 1 does not have

The gliding cursor is one line there, and soft scrolling another. I ran both: the first picture after a key comes as fast as before (2.4 / 5.3 ms), and then five more pictures of the whole pane follow, so one key costs 8.4 ms of processor instead of 3.5 and about 60 MB to the terminal instead of 10. Light round things is there too. I did not try it.

## What surprised me

- **The slow keys are not slow work.** With 400 ms between keys, engine-2d as it is answers in 2.7 / 5.9 ms. After a key it draws on a beat of 60 a second for a while, so the next key waits for the beat, up to 16 ms.
- **The straight way was enough.** The script makes every text of the pane anew at each key. I had a cleverer way ready and did not need it.
- **It looked right at the first try.** The whole page of 592 lines too.
- **Our Vim engine is Rust, and a script of engine-2d is JavaScript.** The engine also runs a program in any language, but such a program cannot ask how wide a text is, so it cannot wrap. I read this in its page and did not try it. To me this weighs most.

## What it means for the editor

**Build on spike 1.** It is as fast or faster, takes a tenth of the memory, has the look of `ph view` with italics, and has the Vim engine in the same program. engine-2d would need four changes first: the key at once, italics and a font, the last row and Ctrl C, and a way to our Vim engine. Only the first is small.

If you want the gliding cursor later, it can be built into spike 1 as a few pictures of one strip. Nobody has tried that yet.

## What was run, read and not checked

- **Run:** all numbers above, with `engine-2d/measure.py`. The pictures, by each program's own way of making one without a terminal. A test of typing, a new line and deleting that gives the same text back. The gliding cursor, which comes to rest. The changed engine for a moment in a hidden pane of ph.
- **Read only:** that there are no italics and two fonts, the last row and Ctrl C, and that a program beside the engine cannot measure.
- **Not checked:** how it looks and feels in a Ghostty window that somebody watches. To see it: `tmp/target/release/e2d .github/adrs/001-markdown-editor/research/spikes/engine-2d/edit.js .github/adrs/001-markdown-editor/research/spikes/engine-2d/para.md glide`. The keys are h j k l, i, a and Escape. Ctrl C ends it, and it never writes the file.
- engine-2d itself was not touched. Its copy with the two lines is in `tmp/`, which git ignores.
