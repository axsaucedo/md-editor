#!/usr/bin/env python3
"""The last row has the colour of its mode, over its whole width, and its words can be read on it."""
import re, sys
from pane import Pane, here

f, bad = here / "tmp/modes.md", 0
f.write_text("# A page\n\none two\n\nthree\n")
f.with_suffix(".notes.txt").unlink(missing_ok=True)

def light(c):
    part = [v / 3294.6 if v <= 10 else ((v / 255 + 0.055) / 1.055) ** 2.4 for v in c]
    return 0.2126 * part[0] + 0.7152 * part[1] + 0.0722 * part[2]

def row(p):
    """Each cell of the last row: the letter, its colour and its ground."""
    last = p.seen[p.seen.rfind(b"\x1b[%d;1H" % p.rows):].split(b"\x1b[?2026l")[0].decode("utf-8", "replace")
    cells, ink, ground = [], None, None
    for code, c in re.findall(r"\x1b\[([^A-Za-z]*[A-Za-z])|([^\x1b])", last):
        if m := re.fullmatch(r"\d+;38;2;(\d+);(\d+);(\d+);48;2;(\d+);(\d+);(\d+)m", code):
            n = [int(v) for v in m.groups()]
            ink, ground = n[:3], n[3:]
        elif code == "K":
            cells.append(("K", ink, ground))
        elif c:
            cells.append((c, ink, ground))
    return cells

p = Pane("-R", f, cols=100)
seen = {}
for keys, name, kind in (("", "READING", "rainbow"), ("j\r", "COMMENT", "orange"), ("a\r", "READING", "rainbow"), ("V", "V-LINE", "blue"), ("\x1b", "READING", "rainbow"), ("ggi", "INSERT", "orange"), ("\x1b", "NORMAL", "purple"),
                         ("v", "VISUAL", "blue"), ("\x16", "V-BLOCK", "blue"), ("\x1b", "NORMAL", "purple"), ("R", "REPLACE", "orange"), ("\x1b", "NORMAL", "purple"), (":s", ":s", "purple"), ("\x1b", "NORMAL", "purple"), ("\x1b", "READING", "rainbow")):
    p.type(keys)
    p.until(lambda foot: foot.strip().startswith(name), 5)
    cells = row(p)
    grounds = [tuple(c[2]) for c in cells if c[2]]
    worst = min((max(light(i), light(g)) + 0.05) / (min(light(i), light(g)) + 0.05) for _, i, g in cells if i)
    r, g, b = grounds[0]
    looks = "rainbow" if len(set(grounds)) > 5 else "orange" if r > g > b else "blue" if b > g > r else "purple" if b > r > g else "none"
    whole = len(grounds) == len(cells) and cells[-1][0] == "K"
    seen.setdefault(kind, set()).add(tuple(sorted(set(grounds))))
    if not p.foot().strip().startswith(name) or looks != kind or not whole or worst < 6.5:
        bad += 1
        print(f"{name}: looks {looks}, whole {whole}, contrast {worst:.1f}: {p.foot()}")
p.kill()
if any(len(s) > 1 for k, s in seen.items() if k != "rainbow"):
    bad += 1
    print("one colour is not always the same:", seen)
print("modes:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
