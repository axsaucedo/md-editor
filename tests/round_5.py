#!/usr/bin/env python3
"""The view goes along when what one is at comes to a third of it from its edge, and it stays under a click."""
import subprocess, sys
from pane import Pane, here

f, bad = here / "tmp/five.md", 0
f.write_text("".join(f"- item {i}\n" for i in range(1, 121)))

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

def steps(how, keys, rows=40, cols=100):
    a = [here / "target/release/md-editor", how, f, "--keys", keys, "--size", f"{cols}x{rows}", "--each", "--trace"]
    out = subprocess.run(a, capture_output=True, text=True, timeout=60).stdout
    return [(int(l.split("\t")[2].split()[0]), int(l.split("\t")[-1])) for l in out.splitlines() if l.startswith("=")]

for rows in (24, 40, 60):
    shown = rows - 1
    down = steps("-M", "j" * 60, rows)
    pitch = (down[-1][1] - down[-21][1]) / 20
    where = [(n * pitch - top) / shown for n, top in down[-20:]]
    check(f"{rows} rows, down", all(abs(w - 2 / 3) < 3 / shown for w in where), where)
    up = steps("-M", "60G" + "k" * 40, rows)[-15:]
    where = [((n - 1) * pitch - top) / shown for n, top in up]
    check(f"{rows} rows, up", all(abs(w - 1 / 3) < 3 / shown for w in where), where)
    check(f"{rows} rows, at both ends", steps("-M", "G", rows)[-1][0] == 120 and steps("-M", "Ggg", rows)[-1] == (1, 0))
    # In normal mode too, and only while one types it is as in Vim.
    n, top = steps("-R", "i<Esc>" + "j" * 60, rows)[-1]
    check(f"{rows} rows, normal mode", abs((n * pitch - top) / shown - 2 / 3) < 3 / shown, n, top)
    n, top = steps("-R", "i" + "<Down>" * 60, rows)[-1]
    check(f"{rows} rows, typing", (n * pitch - top) / shown > 0.8, n, top)

# Points of five rows on a card of the Floor, 65 by 35: a third is seen below the end of the one that one reads, and above its
# beginning on the way up, and not only beside its first row.
text = "".join(f"- point {i} " + "has many words and goes on " * 9 + "\n" for i in range(1, 41))
f.write_text(text)
down = steps("-M", "j" * 30, 35, 65)
pitch = (down[-1][1] - down[-11][1]) / 10
where = [(n * pitch - top) / 34 for n, top in down[-10:]]
check("long points, down, by their end", pitch > 6 and all(w < 2 / 3 + 0.06 for w in where), pitch, where)
where = [((n - 1) * pitch - top) / 34 for n, top in steps("-M", "35G" + "k" * 20, 35, 65)[-10:]]
check("long points, up, by their beginning", all(w > 1 / 3 - 0.06 for w in where), where)
f.write_text("".join(f"- item {i}\n" for i in range(1, 121)))

row = lambda p: ord(p.seen[p.seen.rfind(b"\x1b[1;1H"):].decode("utf-8", "replace").split(chr(0x10EEEE), 1)[1][0])
p = Pane("-M", f)
was = row(p)
p.type("\x1b[<0;300;700M\x1b[<0;300;700m")
first = p.foot().split()[-1]
check("a click far down leaves the view", row(p) == was and first != "1/120", first)
p.type("\x1b[<0;300;700M\x1b[<0;300;700m", 0.1)
p.type("\x1b[<0;300;700M\x1b[<0;300;700m")
check("and two clicks comment on that line", "COMMENT" in p.foot(), p.foot())
p.kill()
print("round 5:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
