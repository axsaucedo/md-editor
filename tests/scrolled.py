"""A page that has been scrolled: the wheel, a click and 2 fingers are for what is seen there, and at rest the terminal gets
nothing and keeps 1 picture of each strip."""
import base64, re, sys
from pane import Pane, check, done, left, own

COLS, ROWS, CELL = 80, 24, 33
WIDE = COLS * 16 * 4
STRIPS = ROWS // 4 + 2
# The marks with which a cell says its row of a picture. The first ones are enough, since a strip has few rows.
MARKS = [chr(c) for c in (0x305, 0x30D, 0x30E, 0x310, 0x312, 0x33D, 0x33E, 0x33F)]
DOWN, UP = "\x1b[<65;300;300M", "\x1b[<64;300;300M"


# Each row of the screen that is one of a picture: the colour is the number of the picture, and the mark the row in it.
SHOWN = re.compile(r"\x1b\[\d+;1H\x1b\[0m(?:\x1b\[1m)?\x1b\[38;2;(\d+);(\d+);(\d+)m\U0010eeee(.)")


def shown(p):
    """The rows of the last screen: the number of the picture, and the row in it."""
    last = p.seen.split(b"\x1b[?2026l")[-2].decode("utf-8", "replace")
    return [(int(r) << 16 | int(g) << 8 | int(b), MARKS.index(mark)) for r, g, b, mark in SHOWN.findall(last)]


def screen(p):
    """What the terminal shows now, as its rows of pixels. To be asked after each step, since the file of an old picture goes."""
    for i, f in re.findall(rb"\x1b_Ga=T[^;]*,i=(\d+)[^;]*;([^\x1b]*)\x1b", p.seen[p.read:]):
        p.pictures[int(i)] = open(base64.b64decode(f), "rb").read()
    p.read = len(p.seen)
    lines = []
    for picture, row in shown(p):
        whole, at = p.pictures[picture], row * CELL
        lines += [whole[(at + y) * WIDE:(at + y + 1) * WIDE] for y in range(CELL)]
    return lines


def still(p):
    """The screen once nothing more goes to the terminal, since a page that still moves has changed everywhere."""
    for _ in range(40):
        before, lines = len(p.seen), screen(p)
        p.pump(0.5)
        if len(p.seen) == before:
            return lines
    sys.exit("the page did not come to rest in 20 s")


def opened(*args):
    p = Pane(*args, rows=ROWS, cols=COLS)
    p.pictures, p.read = {}, 0
    screen(p)
    return p


words = lambda a, b: "".join(f"Words {i}, number {i * 7919 % 1000}.\n\n" for i in range(a, b))
page = own / "page.md"
page.write_text(words(0, 200))
p = opened("-M", page)
for _ in range(12):
    p.type(DOWN * 10, 0.3)
    screen(p)
p.pump(2.5)
before = len(p.seen)
p.pump(1.5)
check("at rest nothing goes to the terminal", len(p.seen) == before, len(p.seen) - before)
gone = {int(i) for i in re.findall(rb"\x1b_Ga=d,d=I,i=(\d+)", p.seen)}
check("many pictures were made", len(p.pictures) > 4 * STRIPS, len(p.pictures))
kept, seen = set(p.pictures) - gone, {picture for picture, _ in shown(p)}
check("and only those on the screen are still in the terminal, all of them", kept == seen and seen, kept, seen)
p.type(DOWN, 0.5)
files = len(list(left.glob("phantom-markdown-*/*.rgba")))
check("the files of the others go with the next key", 0 < files <= 2 * STRIPS, files)
p.close()

# The same task at its 2 places: ticked 10 rows further down the page, and open again when it is clicked from the top.
tasks = own / "tasks.md"
tasks.write_text("".join(f"- [ ] Task {i} has a few words, number {i * 7919 % 1000}\n" for i in range(120)))
click = lambda y: f"\x1b[<0;127;{y}M\x1b[<0;127;{y}m"
ticked = lambda: [i for i, line in enumerate(tasks.read_text().splitlines()) if "[x]" in line]
p = opened(tasks)
p.type(DOWN * 10, 0.8)
# The columns of the boxes, above and below the click. A task has 55 rows of pixels, and BOX is where 1 row of cells more or
# less is another task.
BOX = 177
boxes = lambda: [line[100 * 4:150 * 4] for line in still(p)]
was = boxes()
p.type(click(BOX))
changed = [y for y, (a, b) in enumerate(zip(was, boxes())) if a != b]
check("a click changes the box that is under it, and no other", changed and changed[0] <= BOX <= changed[-1] < changed[0] + 2 * CELL, changed[:1], changed[-1:])
p.type(":w\r", 0.8)
there = ticked()
check("a click ticks 1 task of a scrolled page", len(there) == 1, there)
p.type(UP * 10, 0.8)
p.type(click(BOX + 10 * CELL))
p.type(":w\r", 0.8)
check("and it is the one that was seen there", ticked() == [], there, ticked())
p.close()

# 2 wide tables on a scrolled page: the one under the pointer goes with the fingers, and the other one stays.
wide = lambda *cells: "|" + "".join(f" {c} |" for c in cells) + "\n"
table = lambda name, n: wide(*[f"Unbreakable{name}"] * 14) + wide(*["---"] * 14) + "".join(wide(*[f"unbreakable{name}{i}"] * 14) for i in range(n))
tables = own / "tables.md"
tables.write_text(words(0, 8) + table("one", 4) + "\n" + words(8, 9) + table("two", 6) + "\n" + words(9, 60))
p = opened("-M", tables)
p.type(DOWN * 20, 0.8)
# Only the tables reach the last quarter of the page. Each is a run of rows with something there, and between them is nothing.
side = lambda: [line[WIDE * 3 // 4:] for line in still(p)]
now = side()
nothing, runs = max(set(now), key=now.count), []
for y, line in enumerate(now):
    if line != nothing:
        if not runs or y - runs[-1][1] > 70:
            runs.append([y, y])
        runs[-1][1] = y
check("both tables are there", len(runs) == 2, runs)
if len(runs) == 2:
    for me, other in ((1, 0), (0, 1)):
        was = now
        p.type(f"\x1b[<67;300;{runs[me][0] + 40}M" * 30, 0.8)
        now = side()
        part = lambda screen, which: screen[runs[which][0]:runs[which][1] + 1]
        check(f"2 fingers move table {me + 1}, which is under them", part(was, me) != part(now, me))
        check(f"and not table {other + 1}", part(was, other) == part(now, other))
p.close()
done("scrolled")
