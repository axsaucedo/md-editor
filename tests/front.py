"""Front matter, the lines between --- at the top of a page: a small table while one reads, and text when the cursor goes into it to edit."""
from pane import check, done, here, ran

tmp = here / "tmp/front"
tmp.mkdir(parents=True, exist_ok=True)
page, plain, notes = tmp / "page.md", tmp / "plain.md", tmp / "notes.txt"
FRONT = '---\ntitle: "Tides"\ntags:\n  - sea\nupdated: 2026-12-01\n---\n'
REST = "High water. [there](x.md)\n\n| Day | Time |\n|---|---|\n| Monday | 06:10 |\n\nThe end.\n"

def run(file, how, keys, shot=None):
    """The line, the height of the page and the mode after each key."""
    notes.unlink(missing_ok=True)
    said = ran(*how, file, "--notes", notes, "--keys", keys, "--trace", "--out", tmp / "out.md", *(["--shot", shot] if shot else [])).stdout
    rows = [l.split("\t") for l in said.splitlines() if l.startswith("=\t")]
    return [(int(r[2].split()[0]), int(r[4]), r[1]) for r in rows], said

plain.write_text(REST)
for name, front in ((n, f) for n, f in [("front", FRONT), ("a blank line behind it", FRONT + "\n"), ("closed by dots", FRONT[:-4] + "...\n"), ("one key", "---\ntitle: x\n---\n"), ("a long value", "---\ntitle: >-\n  two lines\n  of it\n\nid: 0a\n---\n")]):
    page.write_text(front + REST)
    first = (front + REST).split("\n").index(REST.split("\n")[0]) + 1
    bare = "\n\n" not in front[-3:]
    for how in (["-M"], ["-R"]):
        # What one sees is the page with a table over it.
        seen, _ = run(page, how, "gg")
        want, _ = run(plain, how, "gg")
        check(f"{name} {how}: it begins at the first words", seen[-1][0] == first, seen)
        if bare:
            check(f"{name} {how}: a table stands over them", seen[-1][1] > want[-1][1] + 40, seen, want)
        for keys in ("j" * 9 + "k" * 12, "Ggg", "G1G", "GH", "V" + "k" * 3, "<C-d><C-u>", "/title<CR>", "/Tides<CR>", "/end<CR>gg", "<Tab>k", "Gd", "<Up>", "zt", "}{", "[["):
            lines = [r[0] for r in run(page, how, keys)[0]]
            check(f"{name} {how} {keys}: the cursor stays out of it", min(lines) >= first, lines)
    # Where nothing can be changed, also with a cursor of its own.
    for keys in ("wgg", "vgg", "wk", "w0kkk", "wH", "w1G"):
        lines = [r[0] for r in run(page, ["-M"], keys)[0]]
        check(f"{name} -M {keys}: the cursor stays out of it", min(lines) > front.rstrip("\n").count("\n") + 1, lines)
    # A comment is on the first words, with their line in the file.
    run(page, ["-M"], "gg<CR>why<CR>")
    check(f"{name}: a comment says the line of the file", f"page.md:{first}: why" in notes.read_text(), notes.read_text() if notes.exists() else "no comment")

    # To edit: out of it at first, k and gg go into it and it is text, and j leaves it again.
    ends = front.rstrip("\n").count("\n") + 1
    start = run(page, [], "<Esc>")[0][-1]
    check(f"{name}: an editor opens behind it", start[0] == first, start)
    if bare:
        up = run(page, [], "k")[0][-1]
        check(f"{name}: k goes to its last line", up[0] == ends and up[1] > start[1] + 40, up, start)
        check(f"{name}: and j out of it", run(page, [], "kj")[0][-1][:2] == start[:2], run(page, [], "kj")[0])
    top = run(page, [], "gg")[0][-1]
    check(f"{name}: gg goes to its first line", top[0] == 1 and top[1] > start[1] + 40, top, start)
    run(page, [], "ggjA!<Esc>G:w<CR>")
    lines = (front + REST).split("\n")
    lines[1] += "!"
    check(f"{name}: it can be changed, and nothing else is", page.read_text() == "\n".join(lines), page.read_text())
    page.write_text(front + REST)
    check(f"{name}: a way through it and back changes nothing", run(page, [], "ggjjjjjjjjkkkkkkkkG")[0] and (tmp / "out.md").read_text() == front + REST)

# The view begins with the table, and comes back to it with the first words. Of a table higher than the window all can be seen.
def tops(keys, *how):
    said = ran(*how, page, "--notes", notes, "--keys", keys, "--trace").stdout
    return [int(l.split("\t")[5]) for l in said.splitlines() if l.startswith("=\t")]

for lines in (8, 90):
    page.write_text("---\n" + "".join(f"key{i}: {i}\n" for i in range(lines)) + "---\n# First\n\n" + "Words.\n\n" * 80)
    for how in ("-M", "-R"):
        for keys in ("Ggg", "<C-e><C-e>gg", "<C-d><C-d><C-d>gg", "jjjjjjjjjjj" + "k" * 11):
            check(f"{lines} lines {how} {keys}: the top again", tops(keys, how)[-1] == 0, tops(keys, how))
        down = tops("<C-d>" * 4, how)
        check(f"{lines} lines {how}: nothing is jumped over", down == [19, 38, 57, 76], down)
    check(f"{lines} lines: in an editor the first words are seen", (tops("<C-d><C-d><C-d>" + "k" * 200, "-R")[-1] == 0) and (tops("jk", )[-1] > 0) == (lines > 40), tops("jk"))

# The view goes up over a table higher than the window and down again, row by row, and what is typed then is seen.
page.write_text("---\n" + "".join(f"key{i}: {i}\n" for i in range(60)) + "---\n# Heading here\n\n" + "Words.\n\n" * 60)
for name, how, before in (("to edit", (), "G"), ("to read", ("-M",), "G"), ("behind the first letter", ("-R",), "<C-d>" * 9 + "w")):
    up = tops(before + "<C-y>" * 260, "--size", "60x20", *how)[len(tops(before, "--size", "60x20", *how)) - 1:]
    check(f"{name}: up to the top, row by row", up[-1] == 0 and all(0 <= a - b <= 1 for a, b in zip(up, up[1:])), up)
    down = tops(before + "<C-y>" * 260 + "<C-e>" * 150, "--size", "60x20", *how)[-150:]
    check(f"{name}: and down again", all(b - a == 1 for a, b in zip(down, down[1:])), down)
for keys in ("jj" + "30<C-y>" * 4, "j" * 8 + "30<C-y>" * 5, "jjv" + "30<C-y>" * 4, "G" + "50<C-y>" * 6):
    check(f"{keys}: up to the top in large steps", tops(keys, "--size", "60x20")[-1] == 0, tops(keys, "--size", "60x20"))
for name, first in (("a comment", "<!-- a note -->"), ("one of 2 lines", "\n\n<!-- a\nnote -->"), ("code", "```sh\nls\npwd\n```"), ("a rule", "***"), ("a picture", "![](gone.png)"), ("a table", "| a |\n|---|\n| b |")):
    page.write_text("---\n" + "".join(f"key{i}: {i}\n" for i in range(60)) + "---\n" + first + "\n\n" + "Words.\n\n" * 60)
    for how in ((), ("-M",), ("-R",)):
        for keys in ("jj" + "<C-y>" * 130, "G" + "30<C-y>" * 10):
            check(f"{name} under it {how} {keys[:9]}: up to the top", tops(keys, *how, "--size", "60x20")[-1] == 0, tops(keys, *how, "--size", "60x20"))
page.write_text("---\n" + "".join(f"key{i}: {i}\n" for i in range(60)) + "---\n# Heading here\n\n" + "Words.\n\n" * 60)
check("what is typed is seen", tops("G" + "<C-y>" * 260 + "ix<Esc>", "--size", "60x20")[-1] > 50)

# Somewhere else in the first words the cursor is seen, and the view doesn't go back to the top.
long = "word " * 900
for name, front, rest, keys in (("a long paragraph", 1, long, "<C-d><C-d><C-d>w"), ("its end", 1, long, "G$"), ("under a long table", 60, "# Heading here\n\n" + "Words.\n\n" * 80, "<C-d><C-d><C-d><C-d><C-d>w"), ("found there", 60, "# Heading here\n\n" + "Words.\n\n" * 80, "/here<CR>")):
    page.write_text("---\n" + "".join(f"key{i}: {i}\n" for i in range(front)) + "---\n" + rest)
    for how in ("-M", "-R"):
        check(f"{name} {how}: the view stays at the cursor", tops(keys, how)[-1] > 10, tops(keys, how))

# What only looks like it stays on the page.
for name, text in [("a rule and a sentence", "---\nNote: this stays.\n\nAnd this too.\n\n---\n\nEnd.\n"), ("a rule and a blank line", "---\n\ntitle: x\n\n---\n"), ("no end", "---\ntitle: x\n\nwords\n"), ("not at the top", "words\n\n---\ntitle: x\n---\n"), ("two rules", "---\n---\nwords\n")]:
    page.write_text(text)
    lines = [r[0] for r in run(page, ["-M"], "Ggg")[0]]
    first = min(n for n, l in enumerate(text.split("\n"), 1) if l.strip("- "))
    check(f"{name}: is read", min(lines) <= first, lines)

# A page with nothing else: empty, and nothing falls over.
for text in (FRONT, FRONT.rstrip("\n"), FRONT + "\n\n"):
    page.write_text(text)
    for how in (["-M"], ["-R"], []):
        for keys in ("jkgGgg", "V<Esc>", "<CR>x<CR>", "<Tab>", "Go", "/x<CR>", "wkj"):
            rows, said = run(page, how, keys)
            check(f"only front matter {how} {keys}", rows and " keys, half in" in said, said[-300:])
    check("only front matter: the table is drawn and nothing else", 200 < run(page, ["-M"], "g")[0][-1][1] < 400, run(page, ["-M"], "g")[0])

# So is each new note of kb. What one types stands below, however the page was opened, and the title stays.
for text, last in ((FRONT + "\n", 8), (FRONT, 7), (FRONT.rstrip("\n"), 7)):
    for how in ([], ["-R"], ["+8"], ["-R", "+8"], ["+1"]):
        for key in "iaoIAO":
            page.write_text(text)
            run(page, how, key + "Hello<Esc>:w<CR>")
            got = page.read_text()
            check(f"{text[-6:]!r} {how}: {key} types below it", got.startswith(FRONT) and got[len(FRONT):].strip("\n") == "Hello", repr(got))
        for key in ("x", "dd", "p", "D", "rX", "J", "~", "cc"):
            page.write_text(text)
            run(page, how, key + "<Esc>:w<CR>")
            check(f"{text[-6:]!r} {how}: {key} leaves it", page.read_text().rstrip("\n") == FRONT.rstrip("\n"), repr(page.read_text()))
    page.write_text(text)
    check("and k shows it to edit", run(page, [], "kk")[0][-1][1] > 150, run(page, [], "kk")[0])

done("front")
