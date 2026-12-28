#!/usr/bin/env python3
"""Two ways in which words were lost: a letter typed on the row of dashes of a table, which nobody sees, and a comment
deleted by one d, since another d had been typed long before."""
import multiprocessing, subprocess, sys
from pane import Pane, here, program

d = here / "tmp/words"
d.mkdir(parents=True, exist_ok=True)
f, notes, out, bad = d / "t.md", d / "n.txt", d / "out.md", 0
page = "top\n\n| A | B |\n| - | - |\n| x | y |\n\nend\n"

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

# Whatever leads to the hidden row goes on to the next one, down or up. As in ph edit, which opens in normal mode.
for how in ([], ["-R"]):
    for keys, line in (("3Gj", 5), ("3G<Down>", 5), ("jjj", 5), ("5Gk", 3), ("5G<Up>", 3), ("4G", 5), ("G4G", 3), (":4<CR>", 5), ("G:4<CR>", 3), ("/- |<CR>", 5), ("3Gjj", 6), ("5Gkk", 2)):
        for then in ("iZ<Esc>", "aZ<Esc>", "xiZ<Esc>"):
            f.write_text(page)
            notes.unlink(missing_ok=True)
            start = "i<Esc>" if how else ""
            p = subprocess.run([program, *how, f, "--notes", notes, "--keys", start + keys, "--trace"], capture_output=True, text=True, timeout=60)
            at = int([l for l in p.stdout.splitlines() if l.startswith("=")][-1].split("\t")[2].split()[0])
            check(f"{how} {keys} goes to line {line}", at == line, at)
            subprocess.run([program, *how, f, "--notes", notes, "--keys", start + keys + then, "--out", out], capture_output=True, timeout=60)
            check(f"{how} {keys}{then} leaves the dashes", "\n| - | - |\n" in out.read_text(), out.read_text())

def text(keys, before):
    f.write_text(before)
    subprocess.run([program, f, "--notes", notes, "--keys", keys, "--out", out], capture_output=True, timeout=60)
    return out.read_text()

# The row can still be written and be deleted with its head, and a table with nothing under it can be left.
check("a table is written by hand", text("o<CR>| a | b |<CR>| - | - |<Esc>", "top\n") == "top\n\n| a | b |\n| - | - |\n", out.read_text())
check("head and dashes go together", text("3Gdj", page).startswith("top\n\n| x | y |\n"), out.read_text())
check("a table at the end of the page", text("GiZ<Esc>", "| a | b |\n| - | - |\n").endswith("\n| - | - |\n"), out.read_text())
# In one burst, as when somebody types fast.
f.write_text(page)
p = Pane(f, "--notes", notes)
p.type("3GjiZ\x1b:w\r")
p.until(lambda foot: "written" in foot, 5)
check("typed fast", f.read_text() == page.replace("x", "Zx"), f.read_text())
p.kill()

# One d counts only for the key right after it.
click = lambda y: f"\x1b[<0;200;{y}M\x1b[<0;200;{y}m"

def deletes(how, name, between):
    """What is wrong, after a d on a comment, something else, and one more d on it."""
    page, notes, wrong = d / f"{how}{name}.md", d / f"{how}{name}.txt", []
    page.write_text("one\n\ntwo\n\nthree\n")
    notes.write_text(f"{page.name}:1: keep me\n    > one\n")
    p = Pane(how, page, "--notes", notes, cols=160)
    on = lambda: "comment 1 of 1" in p.until(lambda foot: "comment 1 of 1" in foot, 4)
    p.type("G]c", 0.1)
    on()
    for k in ("d", *between):
        p.type(k, 0.3)
    p.type("G", 0.2)
    p.type("]c", 0.1)
    if not on():
        wrong.append("not at the comment again")
    p.type("d", 0.1)
    if "again deletes" not in p.until(lambda foot: "deletes this" in foot, 4) or "keep me" not in notes.read_text():
        wrong.append("one d has deleted it")
    p.type("d", 0.1)
    p.until(lambda _: "keep me" not in notes.read_text(), 4)
    if "keep me" in notes.read_text():
        wrong.append("d d does not delete it")
    foot = p.foot()
    p.kill()
    return [f"{how} {name}: {w}: {foot}" for w in wrong]

cases = [(how, name, keys) for how in ("-M", "-R") for name, keys in (("a click elsewhere", [click(230)]), ("a click and Escape", [click(230), "\x1b", "\x1b"]), ("the wheel", ["\x1b[<65;200;200M"]), ("Ctrl-C", ["\x03"]), ("Escape", ["\x1b"]), ("a Z", ["Z"]), ("going away", ["j", "k"]))]
with multiprocessing.get_context("fork").Pool(5) as pool:
    for wrong in pool.starmap(deletes, cases):
        for w in wrong:
            check("comments", False, w)
print("words:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
