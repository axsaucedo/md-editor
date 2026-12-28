#!/usr/bin/env python3
"""A comment that is finished leaves the cursor below it: on the next row, never on one above the comment, however one chose
what it is about. At the end of the page it stays on the comment."""
import concurrent.futures, re, subprocess, sys
from pane import here, program

d = here / "tmp/down"
d.mkdir(parents=True, exist_ok=True)
page, bad = d / "w.md", 0
fill = "that is long enough to go over the edge of the page, since it goes on and on with words that say nothing much at all"
text = f"""# A title

First paragraph {fill}, {fill}, and here it ends.

Second paragraph
is written in
three lines of the file.

- one point {fill}
- two
  goes on in a second line
- three
  - inner

| A | B |
|---|---|
| x | y |
| z | w |

```sh
ls
pwd
```

> A quote
> of two lines.

Last words {fill}.
"""
page.write_text(text)
lines = text.split("\n")
# What is read as one, by the line it begins at, and its last line.
ends = {1: 1, 3: 3, 5: 7, 9: 9, 10: 11, 12: 12, 13: 13, 15: 15, 17: 17, 18: 18, 20: 20, 21: 21, 22: 22, 23: 23, 25: 26, 28: 28}

def block(n):
    return max(b for b in ends if b <= n)

def run(job):
    how, keys, i = job
    notes = d / f"{i}.txt"
    notes.unlink(missing_ok=True)
    said = subprocess.run([program, *how, page, "--notes", notes, "--keys", keys, "--trace", "--size", "90x30"], capture_output=True, text=True, timeout=60).stdout
    rows = [tuple(map(int, l.split("\t")[2].split())) for l in said.splitlines() if l.startswith("=\t")]
    made = notes.read_text() if notes.exists() else ""
    notes.unlink(missing_ok=True)
    return how, keys, rows, made

jobs = []
for how in (["-M"], []):
    for down in range(0, 18):
        for way in ("", "V", "Vj", "Vkk", "w", "wV", "wVj", "wVkk", "wv", "wvj", "$"):
            jobs.append((how, "gg" + "j" * down + way + "<CR>abc<CR>", len(jobs)))
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    seen = 0
    for how, keys, rows, made in pool.map(run, jobs):
        if ": abc" not in made:
            continue
        seen += 1
        before = [r[0] for r in rows[:-5]] or [1]
        last = rows[-1]
        # The furthest that was selected or stood on, to the end of its paragraph if all of that is meant.
        # In normal mode V is Vim's, and takes lines of the file.
        whole = "v" not in keys and ("V" not in keys or how and "w" not in keys)
        far = max([rows[-5][0], *(before[-3:] if "V" in keys else [])]) if len(rows) > 4 else 1
        far = ends[block(far)] if whole else far
        # An empty line at its end has no words, so the comment stands above it.
        while not lines[far - 1]:
            far -= 1
        at_end = far >= 27
        if not (last[0] > far or at_end and last[0] >= 28 or not whole and last > rows[-5]):
            bad += 1
            print(f"{' '.join(how) or 'to edit'} {keys}: from {rows[-5]} to {last}, and it is about lines to {far}")
print("down:", f"{bad} bad of {seen}" if bad else "all good")
sys.exit(bad > 0 or seen < 300)
