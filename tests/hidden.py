"""Comments of HTML, which a page has for whoever writes it: unseen while one reads, and text when the cursor is in one to edit."""
import pathlib, subprocess, sys

root = pathlib.Path(__file__).resolve().parents[1]
program, tmp = root / "target/release/md-editor", root / "tmp/hidden"
tmp.mkdir(parents=True, exist_ok=True)
page, plain, notes, out, bad = tmp / "page.md", tmp / "plain.md", tmp / "notes.txt", tmp / "out.md", 0

def check(what, good, *saw):
    global bad
    if not good:
        bad += 1
        print(f"{what}: {' '.join(str(s) for s in saw)[:400]}")

def run(file, how, keys, shot=None):
    """The line of the cursor, the height of the page and its text after each key."""
    said = subprocess.run([program, *how, file, "--notes", notes, "--keys", keys, "--trace", "--out", out, *(["--shot", shot] if shot else [])], capture_output=True, text=True, timeout=60).stdout
    rows = [l.split("\t") for l in said.splitlines() if l.startswith("=\t")]
    return [(int(r[2].split()[0]), int(r[4])) for r in rows], said

def same(what, text, without):
    """What one sees is the page without them, to the pixel, and the file stays as it is byte by byte."""
    page.write_text(text)
    plain.write_text(without)
    for how in (["-M"], ["-R"]):
        run(page, how, "G", tmp / "a.png")
        run(plain, how, "G", tmp / "b.png")
        check(f"{what} {how}: the same picture", (tmp / "a.png").read_bytes() == (tmp / "b.png").read_bytes())
        run(page, how, "jjjjkkGgg")
        check(f"{what} {how}: the file stays", page.read_text() == text and out.read_text() == text)
    run(page, [], "GggG:w!<CR>")
    check(f"{what}: saved as it was", page.read_text() == text, repr(page.read_text()))

same("on a line", "One.\n\n<!-- a note -->\n\nTwo.\n", "One.\n\nTwo.\n")
same("over several", "One.\n\n<!--\nseveral\n\nlines -->\n\nTwo.\n", "One.\n\nTwo.\n")
same("at the top", "<!-- a note -->\n\n# One\n\nTwo.\n", "# One\n\nTwo.\n")
same("at the end", "One.\n\nTwo.\n\n<!-- a note -->\n", "One.\n\nTwo.\n\n")
same("in a sentence", "One <!-- a note --> goes on.\n\nTwo.\n", "One goes on.\n\nTwo.\n")
same("at the end of one", "- a point <!-- a note -->\n- another\n\nTwo.\n", "- a point\n- another\n\nTwo.\n")
same("both, and front matter", "---\ntitle: x\n---\nOne <!-- a --> goes on.\n\n<!-- b -->\n\nTwo.\n", "One goes on.\n\nTwo.\n")

same("in a quote", "> One\n> <!-- a note -->\n\nTwo.\n", "> One\n\nTwo.\n")
same("between two paragraphs without an empty line", "- One\n  <!-- a -->\n- Two\n", "- One\n- Two\n")
same("two on a line", "One.\n\n<!-- a --> <!-- b -->\n\nTwo.\n", "One.\n\nTwo.\n")
same("right under a table", "| h |\n|---|\n<!-- a -->\n\nTwo.\n", "| h |\n|---|\n\nTwo.\n")
same("beside each other in a sentence", "One <!-- a --><!-- b --> goes <!-- c --> <!-- d --> on.\n\nTwo.\n", "One goes on.\n\nTwo.\n")
same("all of a point", "- <!-- a -->\n- last\n\nTwo.\n", "- last\n\nTwo.\n")

# What is none stays on the page.
for what, text in (("in code", "One.\n\n```html\n<!-- shown -->\n```\n\nTwo.\n"), ("in a word of code", "One `<!-- shown -->` two.\n"), ("without an end", "One.\n\n<!-- shown\n\nTwo.\n"), ("with words behind it", "One.\n\n<!-- a --> shown <!-- b -->\n\nTwo.\n"), ("another tag", "One.\n\n<div>shown</div>\n\nTwo.\n")):
    page.write_text(text)
    said = run(page, ["-M"], "/shown<CR>V<CR>x<CR>")[1]
    check(f"{what}: it is read", "shown" in notes.read_text(), notes.read_text())
    notes.write_text("")

# While one reads the cursor never stands in one, and a comment on the words around it does not quote it.
page.write_text("One <!-- a --> goes on.\n\n<!--\nb\n-->\n\nTwo.\n")
lines = [r[0] for r in run(page, ["-M"], "jkjkGgg")[0]]
check("the cursor passes over it", set(lines) == {1, 7}, lines)
run(page, ["-M"], "gg<CR>why<CR>")
check("and it is not quoted", "One goes on." in notes.read_text() and "<!--" not in notes.read_text(), notes.read_text())
notes.write_text("")

# To edit: text once the cursor is in it, and gone again behind it. What is typed there is saved.
up = run(page, [], "Gkkjj")[0]
check("k goes into it and j out", up[0][0] == 7 and up[1][1] > up[0][1] + 40 and up[-1] == up[0], up)
run(page, [], "4GA more<Esc>gg:w<CR>")
check("it can be changed", page.read_text() == "One <!-- a --> goes on.\n\n<!--\nb more\n-->\n\nTwo.\n", repr(page.read_text()))
run(page, [], "/goes<CR>i<Left><Left><Left><Left><Left><BS>c<Esc>:w<CR>")
check("in a sentence too", page.read_text().count("-->") == 2 and page.read_text().endswith("goes on.\n\n<!--\nb more\n-->\n\nTwo.\n"), repr(page.read_text()))
hidden = run(page, [], "wbwbjkjk<C-d><C-u>GggwwwbbbeeeVjjy")[1]
check("the cursor is seen wherever it goes", "on something hidden 0 times" in hidden, hidden[-300:])

# While one reads the search goes past what nobody sees, on and back, and stays where it was if there is nothing else.
text = "---\ntitle: secret\n---\nOne <!-- secret --> two.\n\n<!-- secret -->\n\nA secret, seen.\n\nLast **secret**.\n"
page.write_text(text)
for how in ("-M", "-R"):
    for keys, line in (("/secret<CR>", 8), ("/secret<CR>n", 10), ("/secret<CR>nn", 8), ("G?secret<CR>", 8), ("/secret<CR>N", 10), ("/title<CR>", 4), ("jj/title<CR>", 10)):
        at = run(page, [how], keys)[0][-1][0]
        check(f"{how} {keys}: what is found is seen", at == line, at)
check("to edit it is found", run(page, [], "/secret<CR>")[0][-1][0] in (2, 4), run(page, [], "/secret<CR>")[0][-1])

print("hidden comments:", f"{bad} bad" if bad else "all good")
sys.exit(bad > 0)
