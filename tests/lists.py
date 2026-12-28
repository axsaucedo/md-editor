# What goes on by itself in lists, quotes, tasks and code: a text, the keys, and what must stand there then.
# The rules are our own, after what VS Code and Obsidian do. "|" in the text after is the cursor.
#   python3 tests/lists.py
import pathlib, re, subprocess, tempfile

here = pathlib.Path(__file__).resolve().parent.parent
CASES = [
    ("o makes the next item", "- a\n", "ob<Esc>", "- a\n- |b\n"),
    ("O makes one before it", "- a\n", "Ob<Esc>", "- |b\n- a\n"),
    ("Enter makes the next item", "* a\n", "A<CR>b<Esc>", "* a\n* |b\n"),
    ("Enter in the middle parts an item", "- ab\n", "0lla<CR><Esc>", "- a\n-| b\n"),
    ("a number counts on", "1. a\n2. b\n", "Goc<Esc>", "1. a\n2. b\n3. |c\n"),
    ("a number with a bracket", "9) a\n", "A<CR>b<Esc>", "9) a\n10) |b\n"),
    ("a list of only ones stays so", "1. a\n1. b\n", "Goc<Esc>", "1. a\n1. b\n1. |c\n"),
    ("a done task is followed by an open one", "- [x] a\n", "ob<Esc>", "- [x] a\n- [ ] |b\n"),
    ("an empty item ends the list", "- a\n", "A<CR><CR>b<Esc>", "- a\n|b\n"),
    ("an empty task ends the list", "- [ ] a\n", "A<CR><CR>b<Esc>", "- [ ] a\n|b\n"),
    ("an empty inner item goes one step out", "1. a\n   - b\n", "GA<CR><CR>c<Esc>", "1. a\n   - b\n2. |c\n"),
    ("an inner list goes on", "- a\n  - b\n", "Goc<Esc>", "- a\n  - b\n  - |c\n"),
    ("a quote goes on", "> a\n", "A<CR>b<Esc>", "> a\n> |b\n"),
    ("an empty line of a quote ends it", "> a\n", "A<CR><CR>b<Esc>", "> a\n|b\n"),
    ("a list in a quote goes on", "> - a\n", "ob<Esc>", "> - a\n> - |b\n"),
    ("its empty item leaves the quote", "> - a\n", "o<CR>b<Esc>", "> - a\n> |b\n"),
    ("Tab puts an item in", "- a\n- b\n", "Go<Tab>c<Esc>", "- a\n- b\n  - |c\n"),
    ("Tab under a number, which begins anew", "1. a\n2. b\n", "Go<Tab>c<Esc>", "1. a\n2. b\n   1. |c\n"),
    ("Shift+Tab takes it out, and it counts on", "1. a\n   1. b\n", "Go<S-Tab>c<Esc>", "1. a\n   1. b\n2. |c\n"),
    ("Tab takes along what is under it", "- a\n- b\n  - c\n\n  d\n- e\n", "jA<Tab>!<Esc>", "- a\n  - b|!\n    - c\n\n    d\n- e\n"),
    ("Shift+Tab takes it along too", "- a\n  - b\n    - c\n- e\n", "jA<S-Tab>!<Esc>", "- a\n- b|!\n  - c\n- e\n"),
    ("Tab with the cursor in the words", "- a\n- bcd\n", "ja<Tab>X<Esc>", "- a\n  - b|Xcd\n"),
    ("the first item cannot go in", "- a\n", "A<Tab>b<Esc>", "- a|b\n"),
    ("Tab in a paragraph is Vim's", "a\n", "A<Tab>b<Esc>", "a   |b\n"),
    ("Backspace takes a mark as a whole", "- a\n", "o<BS>b<Esc>", "- a\n|b\n"),
    ("undo takes the new item in one step", "- a\n", "ob<Esc>u", "- |a\n"),
    ("undo takes an indent with all under it in one step", "- a\n- b\n  - c\n", "jA<Tab><Esc>u", None),
    (". does it once more", "- a\n", "ob<Esc>.", "- a\n- b\n- |b\n"),
    ("a count", "- a\n", "3ob<Esc>", "- a\n- b\n- b\n- |b\n"),
    ("a macro", "- a\n", "qqob<Esc>q@q", "- a\n- b\n- |b\n"),
    ("not in a block of code", "```\n- a\n```\n", "job<Esc>", "```\n- a\n|b\n```\n"),
    ("a line of code keeps its indent", "```\n  a\n```\n", "jA<CR>b<Esc>", "```\n  a\n  |b\n```\n"),
    ("a rule is not a list", "* * *\n", "oa<Esc>", "* * *\n|a\n"),
    ("a new block of code gets its end", "a\n\nb\n", "jo```sh<CR>ls<Esc>", "a\n\n```sh\nl|s\n```\nb\n"),
    ("and in an item too", "- a\n", "A<CR><BS>  ```<CR>ls<Esc>", "- a\n  ```\n  l|s\n  ```\n"),
    ("Ctrl-A counts a number up", "n 1\n", "<C-a>", "n |2\n"),
    (":d deletes a line", "a\nb\nc\n", ":2d<CR>", "a\n|c\n"),
    (":g deletes each line with a word", "a\nb\nab\nc\n", ":g/b/d<CR>", "a\n|c\n"),
    ("an indent is of blanks, also behind a tab", "a\n\tb\n", "2G$>>", "a\n        |b\n"),
    ("Ctrl-O after a line was deleted", "a\nb\nc\nd\ne\nf\n", "3G5G3Gdd<C-o><C-o>", "|a\nb\nd\ne\nf\n"),
    ("a line under an item is not an item", "- a\n  b\n", "2Goc<Esc>", "- a\n  b\n  |c\n"),
]
bad = 0
for name, text, keys, want in CASES:
    with tempfile.TemporaryDirectory(dir=here / "tmp") as d:
        f, out = pathlib.Path(d, "a.md"), pathlib.Path(d, "b.md")
        f.write_text(text)
        p = subprocess.run([here / "target/release/md-editor", f, "--keys", keys, "--out", out, "--size", "80x24"], capture_output=True, text=True, timeout=20)
        got = out.read_text() if out.exists() else p.stderr
        at = re.search(r"times; \S+ \((\d+), (\d+)\)", p.stdout)
        if at and want and "|" in want:
            lines = got.split("\n")
            n, b = int(at[1]) - 1, int(at[2])
            lines[n] = lines[n][:b] + "|" + lines[n][b:]
            got = "\n".join(lines)
    if want is None:
        want = text
    if got != want:
        bad += 1
        print(f"{name}\n  {text!r} {keys}\n  want {want!r}\n  got  {got!r}\n  {p.stdout.strip()[-300:]}")
print(f"{len(CASES)} cases, {bad} bad")
