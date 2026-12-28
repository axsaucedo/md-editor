#!/usr/bin/env python3
"""The owner's three comments of the fourth round: the way back from a link, links that can be reached with words that
are not written yet, and items of a list that are still empty."""
import subprocess, sys
from pane import Pane, here

work = here / "tmp/round-4"
work.mkdir(parents=True, exist_ok=True)
page, other, third = work / "page.md", work / "other.md", work / "third.md"
bad = 0
ESC, TAB, O, I, BACK = "\x1b", "\t", "\x0f", "\x1b[105;5u", "\x7f"

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

def fresh():
    for f in work.iterdir():
        if f.is_file():
            f.unlink()
    page.write_text("# A page\n\nFirst words.\n\nSee [the other](other.md) and [below](#below).\n\n1. [a place in it](other.md#south)\n\n## Below\n\nLast words.\n")
    other.write_text("# Other\n\nWords.\n\n## North\n\nOne.\n\n## South\n\nTwo, and [a third](third.md).\n")
    third.write_text("# Third\n\nWords.\n")

def links(how, start):
    fresh()
    p = Pane(how, page)
    says = lambda what, *words: check(f"{how} {what}", all(w in p.until(lambda foot: all(w in foot for w in words), 6) for w in words), p.foot())
    p.type(start)
    p.type("7G")
    says("on a link it says how it opens", "Tab, then Enter opens other.md#south")
    p.type(TAB + "\r")
    says("Tab and Enter open it", "other.md", "9/11")
    p.type(O)
    says("Ctrl-O goes back to it", "page.md", "Enter opens other.md#south", "7/11")
    p.type(I)
    says("Ctrl-I goes there again", "other.md", "9/11")
    p.type(BACK)
    says("and so does Backspace", "page.md", "Enter opens other.md#south", "7/11")
    p.type("\r")
    says("the link opens again", "other.md", "9/11")
    # Vim's jumps on the page come first.
    p.type("gg")
    p.type(O)
    says("a jump on the page", "other.md", "9/11")
    p.type(O)
    says("and then the page before", "page.md", "7/11")
    p.type("5G" + TAB + TAB + "\r")
    says("a link on the same page", "page.md", "9/11")
    p.type(O)
    says("and back", "page.md", "5/11", "Enter opens #below")
    p.type(O + O + O + O + O)
    says("further back there is nothing", "page.md")
    # A comment on the link, and then the link.
    p.type("7G\r")
    p.type("why?\r")
    p.type("k")
    p.type("7G" + TAB + "\r")
    says("a link with a comment", "other.md", "9/11")
    p.type(ESC)
    p.type("q")
    check(f"{how} closes", p.ended(), p.foot())
    p.kill()

links("-R", "")
links("-R", "i" + ESC)
links("-M", "")

# With words that are not written yet the link opens all the same, and they are there when one comes back.
fresh()
p = Pane("-R", page)
says = lambda what, *words: check(what, all(w in p.until(lambda foot: all(w in foot for w in words), 6) for w in words), p.foot())
p.type("3Gx")
p.type("7G" + TAB + "\r")
says("with words not written", "other.md", "9/11")
check("the file is as it was", "First words." in page.read_text())
p.type("Gx")
p.type("0" + TAB + "\r")
says("two pages with words not written", "third.md")
p.type(O)
says("back to the second", "other.md [+]")
p.type(BACK)
says("back to the first", "page.md [+]", "7/11")
p.type("3G")
p.type("u")
check("what was done can be undone", "[+]" not in p.foot(), p.foot())
p.type("\x12")
says("and done again", "page.md [+]")
p.type(":w\r")
check("written", "\nFist words." in page.read_text(), p.foot(), page.read_text())
p.type(":q\r")
says("it does not close over the other", "other.md [+]", "not written yet")
p.type(BACK)
says("one can go back from there", "page.md")
p.type(ESC)
p.type("q")
says("nor with q", "other.md [+]", "not written yet")
p.type(":w\r")
p.type(":q\r")
check("then it closes", p.ended(), p.foot())
check("the second is written", other.read_text().endswith("Two and [a third](third.md).\n"), other.read_text())
p.kill()
# Killed with two of them, both are asked about.
fresh()
p = Pane("-R", page)
p.type("3Gx7G" + TAB + "\r")
p.type("3Gx")
p.kill()
for f in (page, other):
    p = Pane("-R", f)
    check(f"the words of {f.name} are kept", "never saved" in p.foot(), p.foot())
    p.type("y")
    p.type(":q!\r")
    p.kill()
# And :q! lets go of all of them.
fresh()
p = Pane("-R", page)
p.type("3Gx7G" + TAB + "\r")
p.type("3Gx")
p.type(":q!\r")
check(":q! closes", p.ended(), p.foot())
p.kill()
for f in (page, other):
    p = Pane("-R", f)
    check(f"nothing of {f.name} is left", "never saved" not in p.foot(), p.foot())
    p.kill()

# ---- items with no words yet ----
binary = here / "target/release/md-editor"
f, out = work / "list.md", work / "out.md"

def keys(text, typed, how="-R"):
    f.write_text(text)
    a = [binary, how, f, "--notes", work / "n.txt", "--keys", typed, "--out", out, "--size", "100x20", "--each", "--trace"]
    said = subprocess.run(a, capture_output=True, text=True, timeout=60).stdout
    return out.read_text(), [tuple(map(int, l.split("\t")[2].split())) for l in said.splitlines() if l.startswith("=")], said

for a, b, c in (("- ", "- ", "- "), ("1. ", "2. ", "3. "), ("- [ ] ", "- [ ] ", "- [x] "), ("> - ", "> - ", "> - "), ("* ", "* ", "* ")):
    text = f"Top\n\n{a}one\n{b}\n{c}\n{a}last\n\nEnd\n"
    for how, start in (("-R", ""), ("-R", "i<Esc>"), ("-M", "")):
        for down, up in (("j", "k"), ("<Down>", "<Up>")):
            if start == "" and down != "j":
                continue
            _, at, said = keys(text, start + down * 9 + up * 9, how)
            lines = [l for l, _ in at]
            steps = [l for i, l in enumerate(lines) if i == 0 or l != lines[i - 1]]
            check(f"{b!r} {how} {start} {down} {up} stops at each", all(steps.count(n) == 2 for n in (3, 4, 5, 6)), steps)
            check(f"{b!r} {how} the cursor is seen", "HIDDEN" not in said, said)
    for start in ("", "i<Esc>"):
        for key in ("i", "a", "I", "A", "s", "C"):
            got, _, _ = keys(text, f"{start}5G{key}new<Esc>")
            check(f"{c!r} {start}{key} types behind the mark", got == text.replace(f"{c}\n{a}last", f"{c}new\n{a}last"), got)
        for key in ("x", "X", "D"):
            got, _, _ = keys(text, f"{start}5G{key}")
            check(f"{c!r} {start}{key} leaves the mark", got == text, got)
        got, _, _ = keys(text, f"{start}4Gdd")
        check(f"{b!r} dd", got == text.replace(f"{b}\n", "", 1), got)
        got, at, _ = keys(text, f"{start}4Ganew<Esc>ju")
        check(f"{b!r} undo", got == text and at[-1][0] == 4, got, at[-1])
        got, _, _ = keys(text, f"{start}4Gdjuiback<Esc>")
        check(f"{b!r} dj, undo, type", got == text.replace(f"{b}\n", f"{b}back\n", 1), got)
    # While one types: into each with the arrows.
    got, _, _ = keys(text, "3GA<Down>x<Down>y<Up><Up>z")
    check(f"{b!r} with the arrows", got.splitlines()[2:5] == [a + "onez", b + "x", c + "y"] or got.splitlines()[3:5] == [b + "x", c + "y"], got)
    # As the owner made them.
    got, _, _ = keys(f"Top\n\n{a}one\n", "3Go<Esc>o<Esc>o<Esc>kithis<Esc>kithat<Esc>")
    check(f"{b!r} made with o", [l.split()[-1] for l in got.splitlines()[3:5]] == ["that", "this"], got)

# With the mouse, in a terminal: a click on the row of an empty one, and i.
f.write_text("- one\n- \n- \n- last\n")
p = Pane("-R", f)
p.type("i" + ESC)
rows = {}
for y in range(1, 14):
    p.type(f"\x1b[<0;300;{y * 33 - 16}M\x1b[<0;300;{y * 33 - 16}m", 0.45)
    rows.setdefault(p.foot().split()[-1], y)
check("a click reaches each", all(f"{n}/4" in rows for n in (1, 2, 3, 4)), rows)
y = rows.get("3/4", 1)
p.type(f"\x1b[<0;300;{y * 33 - 16}M\x1b[<0;300;{y * 33 - 16}m", 0.5)
p.type("inew" + ESC)
p.type(":w\r")
check("and one can type there", f.read_text() == "- one\n- \n- new\n- last\n", f.read_text())
p.kill()
print("round 4:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
