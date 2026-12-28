#!/usr/bin/env python3
"""What is selected while one reads is copied with y, each time and not only the first, as words without their marks, and the
last row says so. In a terminal, and through ph to the terminal around it."""
import shutil, sys
from pane import Pane, clip, here

d = here / "tmp/copy"
shutil.rmtree(d, ignore_errors=True)
d.mkdir(parents=True)
page, bad = d / "page.md", 0
page.write_text("# A **big** title\n\none *two* three [four](a.md)\n\n- item `five`\n- six\n\n```sh\nls **x**\n```\n")

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

drag = "\x1b[<0;112;{y}M\x1b[<32;300;{y}M\x1b[<32;1500;{y}M\x1b[<0;1500;{y}m"
ways = {"V and y": ("jV", "one two three four"), "v and y": ("jv$", "one two three four"), "Vj and y": ("jjVj", "item five\nsix"), "V in a title": ("V", "A big title"), "yy": ("j", "one two three four"), "two paragraphs": ("Vj", "A big title\n\none two three four"), "all of it": ("VG", "A big title\n\none two three four\n\nitem five\nsix\n\nls **x**"), "in code nothing is a mark": ("GV", "ls **x**"), "yy in code": ("G", "ls **x**")}
for how in ("-M", "-R"):
    for name, (keys, want) in ways.items():
        p = Pane(how, page, "--notes", d / "n.txt")
        for again in ("", ", again"):
            clip.write_text("from elsewhere")
            p.type("\x1bgg", 0.2)
            p.type(keys, 0.2)
            p.type("yy" if name.startswith("yy") else "y", 0.1)
            foot = p.until(lambda f: "copied" in f, 3)
            check(f"{how} {name}{again}", clip.read_text().rstrip("\n") == want and "copied" in foot and p.foot().split()[0] == "READING", repr(clip.read_text()), foot)
        p.kill()
    p = Pane(how, page, "--notes", d / "n.txt")
    for again in ("", ", again"):
        clip.write_text("from elsewhere")
        p.type("\x1b\x1b", 0.6)  # not a second click of the one before
        p.type(drag.format(y=190), 0.2)
        p.until(lambda f: "copied" in f, 3)
        check(f"{how} a drag{again}", "two" in clip.read_text() and "*" not in clip.read_text(), repr(clip.read_text()))
        clip.write_text("from elsewhere")
        p.type("y", 0.1)
        foot = p.until(lambda f: "copied" in f and "READING" in f, 3)
        check(f"{how} a drag and then y{again}", "two" in clip.read_text() and "*" not in clip.read_text() and "copied" in foot, repr(clip.read_text()), foot)
    # Without a selection, and with a motion that goes nowhere, nothing is copied and nothing is said.
    clip.write_text("from elsewhere")
    p.type("\x1b\x1bgg", 0.3)
    p.type("yfZ", 0.6)
    check(f"{how} what fails copies nothing", clip.read_text() == "from elsewhere" and "copied" not in p.foot(), repr(clip.read_text()), p.foot())
    p.kill()
odd = d / "odd.md"
odd.write_text("# Title\n\n```sh\nls \x1b[31mx\ry\n```\n")
p = Pane("-R", odd, "--notes", d / "n.txt")
clip.write_text("from elsewhere")
p.type("GV", 0.2)
p.type("y", 0.1)
p.until(lambda f: "copied" in f, 3)
now = clip.read_bytes()
check("control characters are not copied", b"[31mx" in now and b"\x1b" not in now and b"\r" not in now, now)
p.kill()
print("copy:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
