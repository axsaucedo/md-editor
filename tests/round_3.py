# What the owner asked for on 27 December, with real keys: pages that are only to read, links by Tab, drawings that stay.
import base64, re, shutil
from pane import Pane, check, done, here, ran

f, notes = here / "tmp/three.md", here / "tmp/three.notes.txt"
for name in ("square.png", "tall.png"):
    shutil.copy(here / "tests/looks" / name, here / "tmp" / name)
page = """# Title

one [two](a.md) and [three](b.md) words

![a square](square.png)

```mermaid
flowchart LR
  a[A] --> b[B]
  b --> c[C]
```

five

six
"""


def run(keys, how="-M", text=page, *more):
    f.write_text(text)
    notes.unlink(missing_ok=True)
    p = ran(how, f, "--notes", notes, "--keys", keys, "--trace", *more)
    steps = [l.split("\t") for l in p.stdout.splitlines() if l.startswith("=\t")]
    said = re.findall(r"(?m)^\S*three\.md:(\d+: .*)", notes.read_text()) if notes.exists() else []
    return steps, said, p.stdout.strip().splitlines()[-1]


text_of = lambda steps: steps[-1][3].replace("\\n", "\n")
# Only to read: no key changes the page, and it says how one can.
for keys in ("dd", "jx", "jddjdd", "Vjd", "vwc", "ihello", "oX", "p", ":s/one/x/<CR>", "J", "jA!", "u", ">>"):
    steps, said, last = run(keys, "-M", page, "--edit", "ph edit three.md")
    check(f"-M and {keys}", text_of(steps) + "\n" == page and not said, text_of(steps)[:80], said)
last = run("jdd", "-M", page, "--edit", "ph edit three.md")[2]
check("it names the way to edit", "ph edit three.md changes it" in last, last)
check("d d q closes", len(run("ddqjjj")[0]) == 2 or "3 keys" in run("ddqjjj")[2], run("ddqjjj")[2])
# dd on a comment deletes it, and beside it nothing.
check("dd on a comment", run("jj<CR>one<CR>kdd")[1] == [], run("jj<CR>one<CR>kdd")[1])
for keys in ("jj<CR>one<CR>dd", "jj<CR>one<CR>kkdd", "jj<CR>one<CR>jdd"):
    steps, said, _ = run(keys)
    check(f"dd beside it, {keys}", len(said) == 1 and text_of(steps) + "\n" == page, said)
# Enter comments, also on a picture and on a line with links. Behind Tab it opens.
check("on a line with links", run("j<CR>x<CR>")[1] == ["3: x"], run("j<CR>x<CR>"))
check("also in normal mode on the link itself", run("jww<CR>x<CR>", "-R")[1] == ["3: x"], run("jww<CR>x<CR>", "-R")[1:])
check("on a picture", run("jj<CR>x<CR>")[1] == ["5: x"], run("jj<CR>x<CR>")[1:])
for keys, says in (("<Tab><CR>", "no a.md"), ("<Tab><Tab><CR>", "no b.md"), ("<Tab><Tab><S-Tab><CR>", "no a.md"), ("<Tab><Tab><Tab><CR>", "square.png"), ("<S-Tab><CR>", "square.png"), ("3G<Tab><Tab><CR>", "no b.md")):
    for how in ("-M", "-R"):
        last = run(keys, how)[2]
        check(f"{how} {keys}", says in last, last)
check("any other key lets go of the link", run("<Tab>j<CR>x<CR>")[1] == ["5: x"], run("<Tab>j<CR>x<CR>")[1:])
# The source of a diagram stays open behind Escape: visual mode goes through its letters.
steps, _, last = run(":9<CR>i<Esc>vjd", "-R")
check("visual mode in a diagram", "\n  a[A] --> b[B]" not in text_of(steps) and "flowchart LR" in text_of(steps) and "```mermaid" in text_of(steps), text_of(steps))
high = lambda keys, how="-R": float(run(keys, how)[0][-1][4])
closed = high("jjj")
check("the source is over the drawing", high(":9<CR>i") > closed + 100 and high(":9<CR>i<Esc>") == high(":9<CR>i"), high(":9<CR>i"), closed)
check("and closed when one leaves or reads", high(":9<CR>i<Esc><Esc>") == closed and high(":9<CR>i<Esc>G") == closed, high(":9<CR>i<Esc><Esc>"), closed)
check("a picture too", high(":5<CR>i") > closed + 20, high(":5<CR>i"), closed)
# Half views: the view goes on by the same height each time, over a picture that is higher than the view, and comes back the same way.
long = "\n\n".join(f"line {i}" for i in range(12)) + "\n\n![tall](tall.png)\n\n" + "\n\n".join(f"more {i}" for i in range(30)) + "\n"
for how in ("-M", "-R"):
    for size in ("100x30", "60x20"):
        half = (int(size.split("x")[1]) - 1) // 2
        steps = run("<C-d>" * 14 + "<C-u>" * 14, how, long, "--size", size)[0]
        tops, lines = [int(s[5]) for s in steps], [int(s[2].split()[0]) for s in steps]
        last = max(tops)
        good = all(abs(b - a - half) < 4 or b == last for a, b in zip([0] + tops[:13], tops[:14])) and all(abs(a - b - half) < 4 or b == 0 for a, b in zip(tops[13:], tops[14:]))
        check(f"the view goes by the same height, {how} {size}", good and lines[:14] == sorted(lines[:14]) and lines[14:] == sorted(lines[14:], reverse=True) and 25 in lines, tops, lines)
# A comment whose words are gone is still to be seen.
f.write_text(page)
earlier = here / "tmp/three.earlier.txt"
earlier.write_text("three.md:5: about words\n    > that are gone\nthree.md:13: about five\n    > five\nthree.md:900: far\n    > away\n")
for how in ("-M", "-R"):
    a, b = (float(run("j", how, page, *more)[0][-1][4]) for more in ((), ("--sent", earlier)))
    check(f"three comments from before are drawn, {how}", b - a > 3 * 60, a, b)
check("a file of them that is not there is no fault", run("j", "-M", page, "--sent", here / "tmp/nothing.txt")[0])
# A line put in before one with a comment, by somebody else, is not in that comment. And the news goes away by itself.
list_ = "# List\n\n- first\n- a new task\n- last\n"
f.write_text(list_)
notes.unlink(missing_ok=True)
p = Pane("-M", f, "--notes", notes)
p.type("jj\rx\r")
f.write_text(list_.replace("- a new", "- one more\n- a new"))
news = p.until(lambda f: "somebody else" in f)
later = p.until(lambda f: "somebody else" not in f)
p.type("G\ry\r")
check("a comment goes with its item", notes.read_text().startswith("three.md:5: x\n    > a new task\n") or "three.md:5: x\n    > a new task\n" in notes.read_text(), notes.read_text())
check("the news goes away by itself", "somebody else" in news and "somebody else" not in later, news, later)
# After a drag q closes.
p.seen = b""
p.type("\x1b[<0;176;150M\x1b[<32;300;150M\x1b[<32;900;150M\x1b[<0;900;150m")
p.type("q")
check("q closes with something selected", p.ended(), p.foot())
p.kill()
# Printed as a picture, the text under it is the page: with its empty lines, the labels of a diagram, and the source of one that is too wide.
f.write_text("# A page\n\n" + "\n\n".join(f"Words {i}." for i in range(12)) + "\n\n```mermaid\nflowchart TD\n    a[Write the plan] --> b{Is it clear?}\n    b -->|yes| c[Build it]\n```\n\n```mermaid\nflowchart LR\n    " + " --> ".join(f"a{i}[box {i}]" for i in range(14)) + "\n```\n\nThe end.\n")
p = Pane("--print", f)
said = "\n".join(l.replace(chr(0x2028), "\n") for b in re.findall(rb"\x1b_ph;\d+;([^\x1b]*)\x1b", p.seen) for l in base64.b64decode(b).decode().split("\n") if l)
check("empty lines in what is printed", "A page\n\nWords 0.\n\n" + "\n\n".join(f"Words {i}." for i in range(1, 12)) + "\n\n" in said, said)
check("the labels too", all(w in said for w in ("Write the plan", "Is it clear?", "yes", "Build it")), said)
check("the source of a wide one", "it is too wide for this page" in said and "flowchart LR" in said and "The end." in said, said)
p.kill()
# Each report of the wheel is one row, whatever stands where the cursor is pushed to. The first cell says which of the 4 rows of a picture it shows.
f.write_text("# A page\n" + "".join(f"\n## Part {i}\n\nWords of part {i}.\n" for i in range(60)))
row = lambda p: [0x305, 0x30D, 0x30E, 0x310].index(ord(p.seen[p.seen.rfind(b"\x1b[1;1H"):].decode("utf-8", "replace").split(chr(0x10EEEE), 1)[1][0]))
down, up = "\x1b[<65;900;600M", "\x1b[<64;900;600M"
talk = "three.md:5: what is this?\n    > gone words\nthree.md:9: " + "more and more words " * 60 + "\n    > also gone\n"
for rows, words in ((24, ""), (31, ""), (32, ""), (33, ""), (24, talk), (32, talk), (14, talk)):
    notes.write_text(words)
    p = Pane("-M", f, "--notes", notes, rows=rows, cols=106)
    came = []
    for burst in (down * 30, up * 13, up * 30 + down * 2, down * 5, up * 3):
        p.type(burst, 0.6)
        p.until(lambda _: row(p) == [2, 1, 2, 3, 0][len(came)], 3)
        came.append(row(p))
    check(f"a row for each report of the wheel, {rows} rows, {len(words)} letters of comments", came == [2, 1, 2, 3, 0], came)
    p.type(up * 40, 0.6)
    steps = [(p.type(down, 0.1), p.until(lambda _: row(p) == i % 4, 3), row(p))[2] for i in range(1, 35)]
    check(f"and one by one, {rows} rows", steps == [i % 4 for i in range(1, 35)], steps)
    p.kill()
# A report that comes in two pieces, late, types nothing.
p = Pane("-R", f)
p.type("\x1b", 0.4)
p.type("[<65;900;600M", 0.4)
check("the rest of a report is no key", row(p) == 1 and "READING" in p.foot(), p.foot())
p.kill()
# 2 fingers sideways reach the program too: a wide table moves, and stands still while the reports lean downwards.
wide = lambda w: "|" + f" {w} |" * 14 + "\n"
# Without the comments of before, or the page is longer than the pane and moves.
notes.unlink(missing_ok=True)
f.write_text(wide("Unbreakablehead") + wide("---") + wide("unbreakablecell") * 4)
p = Pane("-R", f)
side = "\x1b[<67;900;150M"
for what, keys, moves in (("down with sideways in it", (down + side) * 40, False), ("sideways", side * 20, True), ("to its end", side * 600, True), ("past its end", side * 20, False)):
    p.seen = b""
    p.type(keys, 0.6)
    if moves:
        p.until(lambda _: b"\x1b_G" in p.seen, 5)
    check(f"a wide table, {what}", (b"\x1b_G" in p.seen) == moves, len(p.seen))
p.kill()
# Keys typed before the page is there.
fast = here / "tmp/fast.md"
fast.unlink(missing_ok=True)
p = Pane(fast, early="ihello\x1b:wq\r")
check("keys typed before the page is there", fast.exists() and fast.read_text().strip() == "hello", fast.exists() and fast.read_text(), p.foot())
p.kill()
done("round 3")
