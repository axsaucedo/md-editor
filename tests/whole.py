#!/usr/bin/env python3
"""While one reads, V takes a whole paragraph or a whole point of a list, also if it is written in several lines, and so does
a comment on it. Tab finds the link where one is, with something selected too, and Enter comments if Tab has not chosen one."""
import subprocess, sys
from pane import here, program

d = here / "tmp/whole"
d.mkdir(parents=True, exist_ok=True)
f, notes, bad = d / "l.md", d / "n.txt", 0
first = "First point has a first line that goes on in a second line and a third one with link and a fourth."
second = "Second point " + "is long and wraps " * 12 + "there."
text = f"""# T

[top](top.md) of the page
and more.

1. **First point** has a first line
   that goes on in a second line
   and a third one with [link](b.md)
   and a fourth.
2. {second.replace('there.', '[there](c.md).')}

   A second paragraph.
3. Third
   - inner one
     goes on

| A | B |
| - | - |
| x | [cell](d.md) |

[a](a.md) and [b](e.md) and words.

End.
"""

def play(how, keys):
    f.write_text(text)
    notes.unlink(missing_ok=True)
    out = subprocess.run([program, how, f, "--notes", notes, "--keys", keys, "--size", "90x40", "--trace"], capture_output=True, text=True, timeout=60).stdout.splitlines()
    last = [l for l in out if l.startswith("=")][-1].split("\t")
    said = [l[6:] for l in notes.read_text().splitlines() if l.startswith("    > ")] if notes.exists() else []
    return said, last[1], int(last[2].split()[0]), f.read_text() == text

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

for how in ("-M", "-R"):
    for keys, want in {"/First<CR>V": [first], "/third one<CR>V": [first], "/First<CR>": [first], "/goes on in<CR>": [first], "/Second point<CR>V": [second], "/inner<CR>V": ["inner one goes on"], "/of the<CR>V": ["top of the page and more."],
                       "/First<CR>Vj": [first, second], "/First<CR>Vjk": [first], "/Second point<CR>Vk": [first, second], "/Second point<CR>Vkj": [second], "/First<CR>J": [first, second], "/Second point<CR>K": [first, second], "/cell<CR>V": ["x cell"]}.items():
        said, _, _, same = play(how, keys + "<CR>why<CR>")
        check(f"{how} {keys} and Enter", said == want and same, said)
    # Where Tab goes, by the page that Enter then opens, or the comment that Enter then writes.
    for keys, line in {"/First<CR><Tab>": 8, "/fourth<CR><Tab>": 8, "/Second point<CR><Tab>": 10, "/x |<CR><Tab>": 19, "/words\\.<CR><Tab>": 21, "/of the<CR><Tab>": 3, "/A second<CR><Tab>": 19, "/A second<CR><S-Tab>": 10, "/First<CR>V<Tab>": 8, "/First<CR>v<Tab>": 8, "/link<CR>v<Tab>": 8, "/there<CR>vl<Tab>": 10, "/of the<CR>Vj<Tab>": 8, "/of the<CR>Vk<Tab>": 3, "/A second<CR>V<Tab>": 19, "/Third<CR>Vj<Tab>": 19, "/End<CR>Vk<Tab>": 21, "/fourth<CR>Vj<Tab>": 10, "/fourth<CR>V<S-Tab>": 3, "/End<CR>V<Tab>": 3}.items():
        _, mode, at, _ = play(how, keys)
        check(f"{how} {keys} goes to line {line}", at == line and mode == "n", at, mode)
    for keys in ("/link<CR>", "/link<CR>v", "/there<CR>", "/cell<CR>", "/top<CR>"):
        said, _, _, _ = play(how, keys + "<CR>why<CR>")
        check(f"{how} {keys} on a link and Enter comments", len(said) == 1, said)
# V marks the same each time: paragraphs and points of one to five rows on the screen, written in one line of the file or in
# several, at three widths, from their first word, one in the middle and the last.
def wide(cols, keys, page):
    f.write_text(page)
    notes.unlink(missing_ok=True)
    subprocess.run([program, "-M", f, "--notes", notes, "--keys", keys, "--size", f"{cols}x44"], capture_output=True, timeout=60)
    return [l[6:] for l in notes.read_text().splitlines() if l.startswith("    > ")] if notes.exists() else []

for cols in (52, 90, 160):
    for lead, hang in (("", ""), ("- ", "  "), ("3. ", "   "), ("> ", "> ")):
        for rows in (1, 2, 3, 5):
            words = [f"w{i:03}" for i in range(max(3, rows * cols // 8))]
            for lines in (1, 2, 4):
                step = -(-len(words) // lines)
                text_ = ("\n" + hang).join(" ".join(words[i:i + step]) for i in range(0, len(words), step))
                whole = f"before\n\n{lead}{text_}\n\nafter\n"
                for word in (words[0], words[len(words) // 2], words[-1]):
                    for go in ("V", ""):
                        said = wide(cols, f"/{word}<CR>{go}<CR>x<CR>", whole)
                        check(f"{cols} wide, {lead!r}, {rows} rows, {lines} lines in the file, from {word}, {go or 'no V'}", said == [" ".join(words)], said)

# In normal mode V is Vim's: a line of the file.
check("in normal mode V takes a line", play("-R", "/First<CR>i<Esc>V<CR>why<CR>")[0] == ["First point has a first line"], play("-R", "/First<CR>i<Esc>V<CR>why<CR>")[0])
print("whole:", "all good" if not bad else f"{bad} bad")
sys.exit(bool(bad))
