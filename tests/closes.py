#!/usr/bin/env python3
"""Whatever one tries first to close a page closes it, or the last row says what does."""
import multiprocessing, os, sys
from pane import Pane, here

d = here / "tmp/closes"
text = "# Decisions\n\nWords, and [tonight](b.md).\n\n- one\n- two\n\n## More\n\nLast words.\n"
E, CR, T, BACK = "\x1b", "\r", "\t", "\x7f"
cases = []

def play(*case):
    cases.append(case)

def played(name, how, steps, closes=True, says="", cols=140):
    # Several at a time, each in a folder of its own.
    mine = d / str(os.getpid())
    mine.mkdir(parents=True, exist_ok=True)
    page, notes = mine / "a.md", mine / "n.txt"
    (mine / "b.md").write_text("# Tonight\n\nFirst.\n\nSecond words.\n\nThird.\n")
    page.write_text(text)
    notes.unlink(missing_ok=True)
    p = Pane(how, page, "--notes", notes, "--edit", "ph edit a.md", cols=cols)
    for s in steps:
        p.type(s, 0.3)
    ended = p.ended() if closes else False
    foot = p.foot().strip()
    p.kill()
    good = page.read_text() == text and (ended if closes else says in foot)
    return "" if good else f"{name} {how}: {foot[-120:]}"

for how in ("-M", "-R"):
    for keys in ("q", ":q" + CR, ":q!" + CR, ":wq" + CR, ":x" + CR, ":qa" + CR, ":qa!" + CR, ":wqa" + CR, ":quit" + CR, "ZZ", "ZQ"):
        play(repr(keys), how, [keys])
    there = [T, CR, "j", CR, "why" + CR]
    play("a link, a comment there, back", how, [*there, BACK, "q"])
    play("a link, a comment there, Ctrl-O", how, [*there, "\x0f", "q"])
    play("a link, a comment there", how, [*there, "q"])
    play("a comment half typed", how, ["j", CR, "half", E, E, "q"])
    play("a comment half typed says it", how, ["j", CR, "half", "q"], False, "Escape deletes it")
    play("on a comment", how, ["j", CR, "why" + CR, "k", "q"])
    play("a comment on the whole page", how, ["C", "all" + CR, "q"])
    play("after a drag", how, ["\x1b[<0;300;200M\x1b[<32;600;200M\x1b[<0;600;200m", "q"])
    play("Ctrl-C says it", how, ["\x03"], False, "q closes")
    play("Ctrl-C and q", how, ["\x03", "q"])
for refused in ("i", "x", "d", "dd", "c", "r", ">", "@", "o", "p", "u", "\x11", "gU", "zf", "]p", ":w" + CR):
    play(f"after a refused {refused!r}", "-M", [refused, "q"])
    play(f"a refused {refused!r} says it", "-M", [refused], False, "q closes")
    play(f"a refused {refused!r} says it in a narrow pane", "-M", [refused], False, "q closes", 48)
# One q closes, whatever key stood before it.
for key in [*"abcdefghijklmnoprstuvwxyzABDEFGHIJKLMNOPQRSTUVWXYZ0123456789`~!@#$%^&*()-_=+[]{};'\",.<>|\\", "vi", "Vj", "va", '"a', "3d", "di", "ci", "ys", "gU", "\x16", "\x17", "\x01", "\x12", "\x1b[C", "\x1b[3~", E, T, T + T]:
    play(f"{key!r}, then one q", "-M", [key, "q"])
with multiprocessing.get_context("fork").Pool(8) as pool:
    wrong = [w for w in pool.starmap(played, cases) if w]
print(*wrong, sep="\n", end="\n" if wrong else "")
bad = len(wrong)
d.mkdir(parents=True, exist_ok=True)
page = d / "a.md"
# What a refusal says, as long as there is room for it.
far = "~/a/long/way/down/to/the/folder/of/a.md"
for cols, want in ((140, f"only to read here: ph edit {far} changes it   q closes"), (90, "only to read: ph edit a.md   q closes"), (70, "only to read: ph edit a.md   q closes"), (51, "only to read   q closes"), (40, "only to read   q closes")):
    page.write_text(text)
    p = Pane("-M", page, "--edit", "ph edit " + far, cols=cols)
    p.type("x")
    if not p.foot().strip().endswith("a.md  " + want) and p.foot().split("a.md", 1)[1].strip() != want:
        bad += 1
        print(cols, p.foot())
    p.kill()
# With words that are not written ZZ writes them, and ZQ does not.
for keys, want in (("ZZ", "one!"), (":x" + CR, "one!"), ("ZQ", "one\n")):
    page.write_text("one\n")
    p = Pane("-R", page)
    p.type("A!" + E)
    p.type(keys)
    if not p.ended() or want not in page.read_text():
        bad += 1
        print("with words not written", repr(keys), p.foot(), page.read_text())
    p.kill()
print("closes:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
