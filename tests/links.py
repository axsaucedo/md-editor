#!/usr/bin/env python3
"""Tab goes to the first link at or after the line one is at, and Shift+Tab to the one before it. While one reads, a bar shows
the line and nothing shows the letter: a click behind the last link of a line made Tab begin at the top of the page."""
import multiprocessing, sys
from pane import Pane, here

d = here / "tmp/links"
d.mkdir(parents=True, exist_ok=True)
lines = ["[top](top.md) words", "no link here", "words [one](one.md) and [two](two.md) and more words", "no link", "- [item](item.md) with words", "no link at the end"]
text = "\n\n".join(lines) + "\n"

def play(n, how, keys, want):
    page = d / f"{n}.md"
    page.write_text(text)
    page.with_suffix(".notes.txt").unlink(missing_ok=True)
    p = Pane(how, page, "--notes", page.with_suffix(".txt"), cols=140)
    for k in keys:
        at_line(p, *k[1:]) if isinstance(k, tuple) else p.type(k, 0.3)
    foot = p.until(lambda f: want in f, 4)
    p.kill()
    return "" if want in foot else f"{how} {keys}: not {want!r}: {foot.strip()}"

def click(line, x):
    return ("click", line, x)

def at_line(p, line, x):
    """A click on the row of a line, looked for from the top of the page down."""
    for y in range(20, 700, 14):
        p.type(f"\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m", 0.06)
        if p.until(lambda f: f.strip().endswith("/11"), 1).strip().endswith(f" {line}/11"):
            # That may be the empty row above it. Two rows further down are its letters.
            p.pump(0.6)
            p.type(f"\x1b[<0;{x};{y + 28}M\x1b[<0;{x};{y + 28}m", 0.6)
            return

T, S, O = "\t", "\x1b[Z", "Enter opens "
cases = []
for how in ("-M", "-R"):
    for x in (120, 700, 1500):  # at the left, in the middle and far behind the words
        cases += [(how, [click(3, x), T], O + "one.md"), (how, [click(5, x), T], O + "one.md"), (how, [click(5, x), T, T], O + "two.md"), (how, [click(5, x), T, T, T], O + "item.md"),
                  (how, [click(5, x), S], O + "top.md"), (how, [click(9, x), T], O + "item.md"), (how, [click(9, x), S], O + "two.md"), (how, [click(9, x), T, S], O + "two.md"), (how, [click(11, x), S], O + "item.md")]
    cases += [(how, ["jj", T], O + "one.md"), (how, ["jj", S], O + "top.md"), (how, ["/more\r", T], O + "one.md"), (how, ["G", T], O + "top.md"), (how, [T, T], O + "one.md"), (how, ["jj", T, "j", "k", T], O + "one.md"),
              (how, ["]l", "]l"], O + "one.md"), (how, ["]l", "]l", "]l"], O + "two.md"), (how, ["G", "[l", "[l"], O + "two.md"), (how, [T, "]l", T], O + "two.md")]
# In normal mode one sees the letter, and it goes from there.
cases += [("-R", ["i\x1b", "5G0", "]l", "]l"], O + "two.md"), ("-R", ["i\x1b", "5G0", T], O + "one.md"), ("-R", ["i\x1b", "5G0fa", T], O + "two.md"), ("-R", ["i\x1b", "5G$", T], O + "item.md"), ("-R", ["i\x1b", "5G$", S], O + "two.md"), ("-R", ["i\x1b", "5G$", T, S], O + "two.md"), ("-R", ["i\x1b", "5G0", S], O + "top.md")]
with multiprocessing.get_context("fork").Pool(6) as pool:
    wrong = [w for w in pool.starmap(play, [(n, *c) for n, c in enumerate(cases)]) if w]
print(*wrong, sep="\n", end="\n" if wrong else "")
print("links:", f"{len(wrong)} bad" if wrong else "all good")
sys.exit(bool(wrong))
