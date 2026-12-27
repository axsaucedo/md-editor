# Spike 2: the same paragraph on engine-2d

**Question:** do we build the editor on engine-2d, or on the small drawer of spike 1?

**Answer: stay with the drawer of spike 1.** engine-2d can do it, and with two lines changed it is fast enough. But it brings little that the editor needs, takes ten times the memory, and its scripts cannot reach our Vim engine.

## The numbers

The same test for both: a real terminal connection of 120 by 40 cells, 100 keys with 120 ms between them, which is fast typing. The clock runs from the key to the last byte of the next whole picture. A cell says "half of the keys / 95 of 100 / how many of 100 were over 16 ms". The long page is GETTING-STARTED.md of engine-2d, 592 lines.

| | Spike 1 | engine-2d as it is | engine-2d, two lines changed |
|---|---|---|---|
| Short page, typing | 2.5 / 4.0 ms / 0 | 10.2 / 18.6 ms / 17 | 2.2 / 4.8 ms / 0 |
| Short page, moving | 1.7 / 2.9 ms / 0 | 10.3 / 19.8 ms / 22 | 1.8 / 4.7 ms / 0 |
| Long page, typing | 2.9 / 4.7 ms / 1 | 10.3 / 20.9 ms / 20 | 2.9 / 5.9 ms / 0 |
| Long page, moving | 1.9 / 3.2 ms / 0 | 8.9 / 21.3 ms / 22 | 2.5 / 6.1 ms / 0 |
| Processor in 30 s at rest | 0.01 s | 0.05 s | 0.05 s |
| Processor for one key | 1.6 ms | not measured | 3.5 ms |
| Memory, long page | 11 to 14 MB | 121 to 124 MB | 121 to 126 MB |
| Size of the program | 1.4 MB | 13.7 MB and a script of 158 lines | the same |

Memory is from `footprint`. `ps -o rss` says 22 MB and 81 MB.

**Not in these numbers:** what the terminal needs to read and show a picture. Spike 1 hands over only the strip of four rows that changed, about 1 MB. engine-2d hands over the whole pane each time, about 10 MB here. Nobody measured what Ghostty does with that. The Mac was busy in all runs, with a load of 35 to 100.

## The picture

The same paragraph with the cursor on the link, and a part of it three times as large.

![both](pictures/engine-2d-both.png)

![close](pictures/engine-2d-close.png)

I looked at both, large. Both are sharp, and emoji and Japanese letters are right in both. engine-2d has two fonts only, the rounded one of the system and its mono. So its letters are rounder and a little thinner, and it has no italics.

## What engine-2d would have to learn

| | Is it there? | Here |
|---|---|---|
| Styled text that wraps | No, a text has one style | In the script, with the engine's own texts and measures. 45 lines |
| Where each letter stands | Yes, for one line of one style | Enough as it is |
| Editing and scrolling | No | In the script. 20 lines for these few keys |
| A key answered at once | No. **The engine must change** | Two lines in a copy, `engine-2d/now.patch` |
| Italics, another font | No. **The engine must change** | Read in its source |
| The last row, and Ctrl C | The engine keeps them for itself | Read in its page |

So styled text is built on it and not around it. As it is, engine-2d fails the rule of 16 ms at typing pace. With the two lines it passes both rules.

## What engine-2d gives

A gliding cursor is one line there, and soft scrolling another. I ran both. The first picture after a key is as fast as before. Then five more pictures of the whole pane follow, so a key costs 8.4 ms of processor instead of 3.5, and about 60 MB to the terminal instead of 10. Light is there too, and I did not try it.

## What surprised me

- **The slow keys are not slow work.** After a key, engine-2d draws on a beat of 60 a second for a while, and the next key waits for that beat. With 400 ms between keys it answers in 2.7 / 5.9 ms as it is.
- **The straight way was enough.** The script makes every text in the pane anew at each key.
- **Our Vim engine is Rust, and a script of engine-2d is JavaScript.** engine-2d also runs a program in any language, but such a program cannot ask how wide a text is, so it cannot wrap. I read this and did not try it. To me it weighs most.

## What it means for the editor

**Build on spike 1.** It is as fast, takes a tenth of the memory, looks like `ph view` with italics, and has the Vim engine in the same program. engine-2d would first need the key at once, italics and a font, the last row and Ctrl C, and a way to our Vim engine. Only the first is small. A gliding cursor can be tried in spike 1 later, as a few pictures of one strip. Nobody has tried that.

## What was run

- **Run:** every number, with `engine-2d/measure.py`. Both pictures. A test that types, breaks a line and deletes back to the same text. The gliding cursor, which comes to rest. The changed engine for a moment in a hidden pane of ph.
- **Read only:** italics and fonts, the last row and Ctrl C, and that a program beside the engine cannot measure.
- **Not checked:** how it feels in a window that somebody watches. In Ghostty: `tmp/target/release/e2d .github/adrs/001-markdown-editor/research/spikes/engine-2d/edit.js .github/adrs/001-markdown-editor/research/spikes/engine-2d/para.md glide`. The keys are h j k l, i, a and Escape. Ctrl C ends it. It never writes the file.
- engine-2d itself has no change. Its copy with the two lines is in `tmp/`, which git ignores.
