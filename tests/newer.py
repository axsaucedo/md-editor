# Words that were not saved, and a page that somebody else has written since: the question says so, and :w does not write over it.
# The editor is really killed. How the words began, how they went on and what one does then are different in each.
#   python3 tests/newer.py          PHANTOM_MARKDOWN=another/build shows that it fails there
#   python3 tests/newer.py --show   what stands in the last row and in the page after each step, at 100 and at 80 columns
import os, shutil, sys, time
from pane import Pane, check, done, here, state, wrong

box = here / "tmp/newer"
shutil.rmtree(box, ignore_errors=True)
box.mkdir(parents=True)
f = box / "page.md"
ESC, theirs = "\x1b", "one\n\ntwo, and a new line of somebody else\n"


def others(text):
    new = f.with_suffix(".others")
    new.write_text(text)
    new.replace(f)


def left(before="", after="", page="one\n\ntwo\n"):
    """Words typed before and after somebody else writes, and then the editor is killed."""
    shutil.rmtree(state, ignore_errors=True)
    f.write_text(page)
    p = Pane(f)
    p.type(before)
    others(theirs)
    # Another time than that of the last key, whatever the clock of the disk is.
    time.sleep(0.05)
    p.type(after)
    p.kill(9)


def show(cols):
    def step(what):
        print(f"{what}\n    last row: {p.foot().rstrip()!r}\n    page.md:  {f.read_text()!r}")

    print(f"\n---- {cols} columns ----")
    shutil.rmtree(state, ignore_errors=True)
    f.write_text("one\n\ntwo\n")
    p = Pane(f, cols=cols)
    p.type("Omine" + ESC)
    step("1. type a line above, and do not save")
    p.kill(9)
    step("2. the editor is killed")
    others(theirs)
    step("3. somebody else writes the page")
    p = Pane(f, cols=cols)
    step("4. open it again")
    p.type("y")
    step("5. y")
    p.type(":w\r")
    step("6. :w")
    p.close()


if "--show" in sys.argv:
    show(100)
    show(80)
    raise SystemExit

for name, words in (("words from before", ("Omine" + ESC, "")), ("words from before and after", ("Omine" + ESC, "Omore" + ESC))):
    left(*words)
    p = Pane(f, cols=80)
    foot = p.foot()
    check(f"{name}: it says that the page changed, and both keys", all(w in foot for w in ("never saved", "changed since", "y takes", "n leaves them")), foot)
    foot = p.type("y")
    check(f"{name}: and after y what one can do", all(w in foot for w in ("newer", ":w!", ":e!")), foot)
    for keys in (":w\r", ":wq\r", "ZZ"):
        p.type(keys)
        check(f"{name}: {keys!r} does not write over it", f.read_text() == theirs, f.read_text())
        if wrong:
            break  # an editor that wrote closes at the next one
    # Killed once more before anybody has decided: it is asked in the same way.
    p.kill(9)
    p = Pane(f, cols=80)
    check(f"{name}: the same after a second kill", "changed since" in p.foot(), p.foot())
    p.type("y")
    p.type(":w\r")
    check(f"{name}: and still not written over", f.read_text() == theirs, f.read_text())
    p.type(":w!\r")
    check(f"{name}: :w! does", "mine\n" in f.read_text() and "somebody" not in f.read_text(), f.read_text())
    p.close()

left("Omine" + ESC)
p = Pane(f)
p.type("y")
p.type(":e!\r")
p.type("Omine too" + ESC)
p.type(":w\r")
check(":e! takes theirs, and one goes on from there", f.read_text() == "mine too\n" + theirs, f.read_text())
p.close()

# Nobody else has written: as it was, and :w writes. Also after a save, and for a page that is not there yet.
for name, keys, page in (("a page as it was", "Omine" + ESC, "one\n"), ("after a save", "Oa" + ESC + ":w\rOmine" + ESC, "one\n"), ("a new page", "imine" + ESC, None), ("the same text written anew", "Omine" + ESC, "one\n")):
    shutil.rmtree(state, ignore_errors=True)
    f.unlink(missing_ok=True)
    if page:
        f.write_text(page)
    p = Pane(f)
    p.type(keys)
    p.kill(9)
    if "anew" in name:
        others(page)
    p = Pane(f)
    check(f"{name}: it asks as ever", "never saved" in p.foot() and "changed since" not in p.foot(), p.foot())
    p.type("y")
    p.type(":w\r")
    check(f"{name}: and :w writes", f.exists() and f.read_text().startswith("mine\n"), p.foot())
    p.close()

# Words that were kept without a note of what the page was, and the page has an old time: nobody knows, so it is not written over.
left("Omine" + ESC)
next((state / "phantom-markdown").glob("*.unsaved")).write_text(f"{f}\nmine\n")
os.utime(f, (time.time() - 100, time.time() - 100))
p = Pane(f)
check("words without a note of the page are asked about", "never saved" in p.foot() and "changed since" in p.foot(), p.foot())
p.type("y")
p.type(":w\r")
check("and do not go over it", f.read_text() == theirs, f.read_text())
p.close()

done("newer")
