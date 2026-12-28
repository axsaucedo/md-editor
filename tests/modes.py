#!/usr/bin/env python3
"""The last row has the colours of its mode, over its whole width. Its words can be read on them, and no two modes look alike."""
import colorsys, itertools, math, re, sys
from pane import Pane, here

f, bad = here / "tmp/modes.md", 0
f.write_text("# A page\n\none two\n\nthree\n")
f.with_suffix(".notes.txt").unlink(missing_ok=True)

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

flat = lambda c: [v / 3294.6 if v <= 10 else ((v / 255 + 0.055) / 1.055) ** 2.4 for v in c]
light = lambda c: sum(w * v for w, v in zip((0.2126, 0.7152, 0.0722), flat(c)))
contrast = lambda a, b: (max(light(a), light(b)) + 0.05) / (min(light(a), light(b)) + 0.05)

def seen(c):
    """A colour as an eye takes it (Oklab): 0.02 is a difference that one just sees."""
    r, g, b = flat(c)
    l, m, s = ((x * r + y * g + z * b) ** (1 / 3) for x, y, z in ((0.4122, 0.5363, 0.0515), (0.2119, 0.6807, 0.1074), (0.0883, 0.2817, 0.6300)))
    return (0.2105 * l + 0.7936 * m - 0.0041 * s, 1.9780 * l - 2.4286 * m + 0.4506 * s, 0.0259 * l + 0.7828 * m - 0.8087 * s)

def row(p):
    """Each cell of the last row: the letter, its colour and its ground."""
    last = p.seen[p.seen.rfind(b"\x1b[%d;1H" % p.rows):].split(b"\x1b[?2026l")[0].decode("utf-8", "replace")
    cells, ink, ground = [], None, None
    for code, c in re.findall(r"\x1b\[([^A-Za-z]*[A-Za-z])|([^\x1b])", last):
        if m := re.fullmatch(r"\d+;38;2;(\d+);(\d+);(\d+);48;2;(\d+);(\d+);(\d+)m", code):
            n = [int(v) for v in m.groups()]
            ink, ground = n[:3], n[3:]
        elif code == "K" or c:
            cells.append((c or "K", ink, ground))
    return cells

p = Pane("-R", f, cols=100)
looks = {}
for keys, name, like in (("", "READING", "READING"), ("j\r", "COMMENT", "COMMENT"), ("a\r", "READING", "READING"), ("V", "V-LINE", "VISUAL"), ("\x1b", "READING", "READING"), ("ggi", "INSERT", "INSERT"), ("\x1b", "NORMAL", "NORMAL"),
                         ("v", "VISUAL", "VISUAL"), ("\x16", "V-BLOCK", "VISUAL"), ("\x1b", "NORMAL", "NORMAL"), ("R", "REPLACE", "INSERT"), ("\x1b", "NORMAL", "NORMAL"), (":s", ":s", "NORMAL"), ("\x1b", "NORMAL", "NORMAL"), ("\x1b", "READING", "READING")):
    p.type(keys)
    p.until(lambda foot: foot.strip().startswith(name), 5)
    cells = row(p)
    check(f"{name} is said", p.foot().strip().startswith(name), p.foot())
    if name == ":s":
        check("a command is on the ground of its mode", all(g for _, _, g in cells) and cells[0][2] == looks["NORMAL"][0], cells)
        continue
    grounds = [g for _, _, g in cells]
    check(f"{name} fills the row", len(cells) == 100 and all(grounds) and cells[-1][0] == "K", len(cells))
    check(f"{name} is always the same", looks.setdefault(like, grounds) == grounds)
    check(f"{name} can be read", min(contrast(i, g) for _, i, g in cells) >= 5.4, min(contrast(i, g) for _, i, g in cells))
    hues = {round(colorsys.rgb_to_hsv(*g)[0] * 12) % 12 for g in grounds}
    check(f"{name} has its hues", grounds[0] != grounds[-1] and (len(hues) > 3) == (like == "READING"), hues)
    if like == "READING":  # purple, blue and red, as in the frames of ph
        first, middle, last = grounds[0], grounds[49], grounds[-1]
        check("reading goes through the three that lead", first[2] > first[0] > first[1] and middle[2] > middle[1] > middle[0] and last[0] > last[2] > last[1], first, middle, last)
p.kill()
for (a, x), (b, y) in itertools.combinations(looks.items(), 2):
    far = [math.dist(seen(c), seen(d)) for c, d in zip(x, y)]
    check(f"{a} is not like {b}", sum(far[:9]) / 9 > 0.09 and sum(far) / len(far) > 0.09, f"{sum(far[:9]) / 9:.3f} at the name, {sum(far) / len(far):.3f} over the row")
print("modes:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
