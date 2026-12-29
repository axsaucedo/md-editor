# The page that is opened to read. With -M no key changes it. With -R only a key that edits does, and Escape comes back.
#   python3 tests/locked.py [RUNS] [SEED]
import pathlib, random, re, subprocess, sys
from pane import Pane, here, opened

runs, seed = int(sys.argv[1]) if len(sys.argv) > 1 else 60, int(sys.argv[2]) if len(sys.argv) > 2 else 1
f, notes, bad = here / "tmp/locked.md", here / "tmp/locked.notes.txt", 0
said = lambda: re.sub(r"(?m)^\S*locked\.md:", "p:", notes.read_text()).splitlines() if notes.exists() else []

# Whole commands of Vim that move, select and change, some behind a count, a register or in visual mode, each from a
# clean start. All of it goes into a page that must not change.
keys = """j k j k j k G gg { } ( ) w b e W ge 0 $ ^ h l fe ; , % * n N /the<CR> ?a<CR> <C-d> <C-u> <C-f> <C-b> <C-e> <C-y> H M L zt zz zb ]c [c <Down> <Up> ]l [l <BS> <C-o>
 yy yiw "ayy ma `a 'a x a A o O I c cw cnw dd dw diw dap D cc ciw C s S u r~ ri R~ p P "ap "bdap J u <C-r> . ~ g~w g~iw guw gUU gUiw gJ gp g& gi >> << >j >ip =ap ! !ip & @a @i <C-a> <C-x> ]p [p zp <Del> d} d2j d2ap dfa "add
 :d<CR> :s/e/x/<CR> :%s/e/x/<CR> :2,5d<CR> :g/a/d<CR> :w<CR> :w!<CR> :x<CR> :wq<CR> :normal<CR> :3<CR> :noh<CR> <CR>note<CR> <CR>more<CR> <CR><Esc> <CR><C-u><CR>""".split()
in_visual = "ip iw jj e $ d c <CR>note<CR> x r~ s<Esc> u U ~ J > < = p P gu gJ : <CR><Esc> y Y D X <C-a> o I<Esc> A<Esc> R C".split()


def command(r):
    if r.random() < 0.3:
        return "<Esc><Esc>" + r.choice(["v", "V", "<C-v>"]) + "".join(r.choice(in_visual[:5]) for _ in range(r.randint(0, 2))) + r.choice(in_visual)
    return "<Esc><Esc>" + r.choice(["", "", "", "3", '"b', '3"b', '"b2', '2"b3']) + r.choice(keys)


opened.write_text("")
pages = [here / "sample/page.md", here / "README.md", here / "sample/second.md", here / "src/code.rs", here / "Makefile", here / "tests/looks/diagrams.md", here / "tests/looks/tables.md"]
for n in range(runs):
    r = random.Random(f"{seed}/{n}")
    page = pages[n % len(pages)]
    f = here / f"tmp/locked{page.suffix}"
    f.write_bytes(page.read_bytes())
    notes.unlink(missing_ok=True)
    typed = "".join(command(r) for _ in range(150))
    p = subprocess.run([here / "target/release/md-editor", "-M", f, "--keys", typed, "--out", here / "tmp/locked.out", "--size", f"{r.choice([60, 100, 140])}x30"], capture_output=True, text=True, timeout=120)
    now = (here / "tmp/locked.out").read_bytes() if p.returncode == 0 else b""
    # A link may have led to another page.
    whole = {q.read_bytes() for q in [page, *here.rglob("*.md")] if "tmp" not in q.parts and "target" not in q.parts}
    if p.returncode or f.read_bytes() != page.read_bytes() or now not in whole or "beside its place 0 times" not in p.stdout or "hidden 0 times" not in p.stdout:
        bad += 1
        import difflib
        print("\n".join(list(difflib.unified_diff(page.read_text().split("\n"), now.decode().split("\n"), lineterm="", n=0))[:8]))
        print("run", n, p.returncode, p.stdout[-300:], p.stderr[-300:], re.findall(r"<[^>]*>|.", typed)[:int((re.findall(r"by key (\d+)", p.stdout) or ["0"])[0])][-14:])
print(f"{runs} runs over a page that is only read, {bad} bad")

# With -R: moving, selecting and commenting never change the page, and no comment is there twice, also not when the page
# changes under it. Each comment and each change of one has a number of its own. A 0 before one is Escape twice, since behind
# a v or a V it would be a command that changes what is selected.
moves = """j k j k j k J K J K 3J 2K G gg { } w b e 0 $ ^ h l fe ; * n /the<CR> <C-d> <C-u> <C-e> <C-y> H M L zz ]c [c ]c [c <Down> <Up> ]l <C-o> <Esc> <Esc> <Esc>
 v V <C-v> vj Vj VJJ vJK 0viw 0vip 0yy 0yiw 0i<Esc> 0a<Esc> 0A<Esc> 0d<Esc> 0c<Esc> :3<CR> :9<CR> <CR>N<CR> <CR>N<CR> <CR>N<CR> <CR>N<Esc><Esc> <CR>N<Esc>N<CR> V<CR>N<CR> VJJ<CR>N<CR> vw<CR>N<CR> <CR><Esc> <CR>jjjN<Esc>jj<CR>""".split()
edits = "x dd dw D J A!<Esc> ox<Esc> O<Esc> u u u <C-r> . p cwnew<Esc> ggJ >> :s/e/x/<CR> :w<CR> Vd vjd dip".split()
worse = 0
for n in range(runs * 2):
    r = random.Random(f"r{seed}/{n}")
    page = pages[n % len(pages)] if n % 2 else pages[0]
    edited = n % 4 == 0 and page.suffix == ".md"
    f = here / f"tmp/locked{page.suffix}"
    f.write_bytes(page.read_bytes())
    notes.unlink(missing_ok=True)
    count, typed = iter(range(1000, 9999)), ""
    for _ in range(100):
        typed += re.sub("N", lambda m: f"n{next(count)}.", re.sub("^0(?=.)", "<Esc><Esc>", r.choice(edits if edited and r.random() < 0.3 else moves)))
    p = subprocess.run([here / "target/release/md-editor", "-R", f, "--notes", notes, "--keys", typed, "--out", here / "tmp/locked.out", "--size", f"{r.choice([60, 100, 140])}x30"], capture_output=True, text=True, timeout=120)
    text = notes.read_text() if notes.exists() else ""
    # Below a change that was cut off stand the words it would take the place of, once, and they are no second comment.
    alone = re.sub(r"(?m)^    \(in place of\) .*\n(?:    (?!> ).*\n)*", "", text)
    twice = [w for w in set(re.findall(r"n\d{4}\.", alone)) if alone.count(w) > 1]
    twice += ["two old ones in one"] if any(c.count("(in place of) ") > 1 or "(in place of) " in c and "(unfinished) " not in c for c in re.split(r"(?m)^(?=\S)", text)) else []
    whole = {q.read_bytes() for q in [page, *here.rglob("*.md")] if "tmp" not in q.parts and "target" not in q.parts}
    if p.returncode or twice or not edited and ((here / "tmp/locked.out").read_bytes() not in whole or f.read_bytes() != page.read_bytes()) or "hidden 0 times, beside its place 0 times" not in p.stdout:
        worse += 1
        print("moving, run", n, page.name, p.returncode, twice, p.stdout[-400:], p.stderr[-300:], typed if twice else "")
print(f"{runs * 2} runs of moving, selecting and commenting, {worse} bad")
bad += worse


def session(name, text, steps, kind=".md", how="-R"):
    global bad
    f = here / f"tmp/locked{kind}"
    f.write_text(text)
    notes.unlink(missing_ok=True)
    p = Pane(how, f)
    for typed, look in steps:
        foot = p.type(typed)
        # A busy Mac draws later.
        for _ in range(40):
            if look(f.read_text(), foot):
                break
            foot = p.type("", 0.3)
        else:
            bad += 1
            print(f"{name}: not after {typed!r}: {foot!r} {f.read_text()!r} {said()}")
    p.close()


click = lambda x, y: f"\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m"
page = "# Title\n\none two three\n\n- item a\n- item b\n\n```\nx = 1\ny = 2\n```\n\n| a | b |\n|---|---|\n| c | d |\n"
session("j goes from thing to thing, and c comments", page, [
    ("", lambda t, b: "READING" in b and "1/" in b), ("j", lambda t, b: "3/" in b), ("jj", lambda t, b: "6/" in b), ("j", lambda t, b: "9/" in b), ("j", lambda t, b: "10/" in b),
    ("\rwhy 2?\r", lambda t, b: said() == ["p:10: why 2?", "    > y = 2"]), ("j", lambda t, b: "15/" in b), ("kk", lambda t, b: "comment 1 of 1" in b), ("k3k", lambda t, b: "5/" in b)])
session("change and remove", page, [("j\rone\r", lambda t, b: said()[0] == "p:3: one"), ("\x0c", lambda t, b: "5/" in b), ("k\r more\r", lambda t, b: said()[0] == "p:3: one more" and "kept" in b), ("\r\x15\r", lambda t, b: said() == [] and "gone" in b)])
session("up and down in a comment", page, [("j\rone two\x1b\rthree\x1b[A!\x1b[B?\r", lambda t, b: "!" in said()[0] and "?" in said()[1])])
session("a row of a table", page, [("G\rx\r", lambda t, b: said() == ["p:15: x", "    > c d"])])
session("some words", page, [("jwve\r", lambda t, b: "COMMENT" in b and "Enter finishes it" in b), ("hm\r", lambda t, b: said() == ["p:3: hm", "    > two"])])
session("Vim's keys work at once, and u takes them back", page, [("jddu:w\r", lambda t, b: "NORMAL" in b and t == page), ("\x1bjA!\x1b:w\r", lambda t, b: "- item a!\n" in t), ("\x1b:s/!/?/\r:w\r", lambda t, b: "- item a?\n" in t and "READING" in b)])
session("sideways is normal mode, and up and down stay there", page, [("jl", lambda t, b: "NORMAL" in b), ("jjj", lambda t, b: "6/" in b and "NORMAL" in b), ("\x1b", lambda t, b: "READING" in b), ("j", lambda t, b: "9/" in b)])
session("a refused command does not go on as another one", page, [("jdapdiw", lambda t, b: "READING" in b), ("@agUiwrx", lambda t, b: "READING" in b and t == page)], how="-M")
session("i edits, Escape comes back", page, [("jinew \x1b", lambda t, b: "NORMAL" in b), ("\x1b", lambda t, b: "not written" in b and "READING" in b and "[+]" in b and t == page), ("q", lambda t, b: "not written" in b and "READING" in b), (":w\r", lambda t, b: "new one two" in t and "written" in b and "READING" in b), ("\x0c", lambda t, b: "3/" in b), ("jq", lambda t, b: "new one two" in t)])
session("and from insert it is two of them, also with one more layer between", page, [("jiA", lambda t, b: "INSERT" in b), ("\x1b", lambda t, b: "NORMAL" in b), ("v", lambda t, b: "VISUAL" in b), ("\x1b", lambda t, b: "NORMAL" in b), ("u\x1b", lambda t, b: "READING" in b and "[+]" not in b), ("i\x1b\x1b", lambda t, b: "READING" in b)])
session("a link by key and by click", "a [there](other.md) b\n\nend\n", [("\x1b[B", lambda t, b: "Enter opens other.md" in b), ("\r", lambda t, b: "other.md" in b and "READING" in b), ("\x7f", lambda t, b: "locked.md" in b), (click(150, 60), lambda t, b: "other.md" in b)])
session("Enter on a line with a link comments", "a [there](other.md) b\n\nend\n", [("\rhey\r", lambda t, b: said() == ["p:1: hey", "    > a there b"])])
session("two clicks comment, one on the comment changes it", page, [(click(150, 170) * 2 + "hey\r", lambda t, b: said() == ["p:3: hey", "    > one two three"]), (click(200, 265) + "!\r", lambda t, b: said()[0] == "p:3: hey!")])
diff = "diff --git a/one.py b/one.py\nindex 1..2 100644\n--- a/one.py\n+++ b/one.py\n@@ -4,3 +4,3 @@ def f():\n a\n-b\n+c\n d\ndiff --git a/two.py b/two.py\n--- a/two.py\n+++ b/two.py\n@@ -1 +1,2 @@\n x\n+y\n"
session("a comment in a diff is about the file", diff, [("/^+y\r\x1b", lambda t, b: "READING" in b), ("\rgood\r", lambda t, b: said()[0] == "two.py:2: good"), ("/^+c\r\rno\r", lambda t, b: said()[0] == "one.py:5: no"), ("i", lambda t, b: "only to read" in b)], ".diff")
f = here / "tmp/locked.md"
f.write_text(page)
p = Pane("-M", f)
foot = p.type("ji")
if "only to read" not in foot or "READING" not in foot:
    bad += 1
    print("-M:", foot)
p.close()
print("locked: all good" if not bad else f"locked: {bad} bad")
sys.exit(bad > 0)
