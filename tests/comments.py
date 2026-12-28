# Comments, with the keys that a hand types. Each of the first ones went wrong in the owner's hands, on their page.
#   python3 tests/comments.py          MD_EDITOR=another/build shows that they fail there
import re, subprocess
from pane import here, program

f, notes, out, bad = here / "tmp/comments.md", here / "tmp/comments.notes.txt", here / "tmp/comments.out", 0
page = """# Try it

**One two three.** Four five six.

## 1. A picture

- item a
- item b

```mermaid
flowchart LR
  a[A] --> b[B]
  b --> c[C]
```

last line
"""


def after(keys, text=page, how="-R", old=""):
    """The page and the comments behind the keys, and the last line that the program says."""
    f.write_text(text)
    notes.write_text(old)
    p = subprocess.run([program, how, f, "--notes", notes, "--keys", keys, "--out", out], capture_output=True, text=True, timeout=60)
    heads = re.findall(r"(?m)^\S*comments\.md:(\d+: .*)", notes.read_text())
    return out.read_text(), heads, notes.read_text(), p.stdout


def check(name, keys, heads=None, text=page, says=None, **more):
    global bad
    now, had, all_of, said = after(keys, **more)
    if now != text or heads is not None and had != heads or says and says not in said:
        bad += 1
        print(f"{name}: {keys!r} gives {had} {'and another page: ' + repr(now[:200]) if now != text else ''} {said.splitlines()[-1:]}")


# J and K select, and the text stays as it is, from everywhere.
for keys in ("jJJ", "jJJKK", "GKKK", "jlJJ", "jlKK", "jvJJ", "jVJJ", "jVJKKK", "jiab<Esc>uJJ", "jl3J", "jwJ<Esc>jJ"):
    check("J and K change nothing", keys, [])
check("J and Enter comment on all of it", "jJJ<CR>all<CR>", ["3: all"])
# The page changed under a comment and then the comment is changed: it stays one.
joined = page.replace("six.\n\n## 1", "six. ## 1", 1)
check("a comment whose words changed", "j<CR>one<CR>k:3<CR>A more<Esc><Esc>j<CR> x<CR>", ["3: one x"], page.replace("six.", "six. more", 1))
check("the same, by its number", "j<CR>one<CR>:3<CR>i<Esc>A more<Esc>]c<CR> x<CR>", ["3: one x"], page.replace("six.", "six. more", 1))
check("a comment in a diagram that changed", ":12<CR><CR>one<CR>:12<CR>i<Esc>A<BS><Esc>]c<CR> x<CR>", ["10: one x"], page.replace("b[B]\n  b", "b[B\n  b", 1))
# Many lines selected over a line that has a comment: a new one, and it begins empty.
check("a selection has a comment of its own", "j<CR>one<CR>kkVjj<CR>two<CR>", ["3: one", "3: two"])
# Enter on the line begins a new one, each time.
check("more on one line", "j<CR>one<CR>kk<CR>two<CR>kkk<CR>three<CR>", ["3: one", "3: two", "3: three"])
# After Enter one is on what comes next, and a letter that moves is no letter of the comment.
check("finished with Enter", "j<CR>one<CR>jkjkjjjkkk", ["3: one"])
# The row of a comment is one more on the way, down and up, reading and in normal mode.
for name, to in (("reading", "j"), ("normal", "jl")):
    check(f"to its row in {name}", f"{to}<CR>one<CR>k<CR> more<CR>", ["3: one more"])
    check(f"dd deletes it in {name}", f"{to}<CR>one<CR>kdd", [])
    check(f"one d is not enough in {name}", f"{to}<CR>one<CR>kdj", ["3: one"])
check("j comes to it from above", "j<CR>one<CR>ggjj<CR> more<CR>", ["3: one more"])
check("and to two, one behind the other", "j<CR>one<CR>kk<CR>two<CR>ggjjj<CR> more<CR>", ["3: one", "3: two more"])
check("what changes a line does not change the page from there", "j<CR>one<CR>kJ", ["3: one"])
for k in "D C s S r R p P X o O ~ < > = c".split():
    check(f"{k} on a comment", f"j<CR>one<CR>k{k.replace('<', '<lt>') if k == '<' else k}<Esc><Esc>", ["3: one"])
# Escape asks, and only a second one deletes.
check("Escape once asks", "j<CR>one<Esc>", ["3: (unfinished) one"])
check("and any other key goes on", "j<CR>one<Esc> two<CR>", ["3: one two"])
check("twice deletes", "j<CR>one<Esc><Esc>", [])
check("twice leaves one that was there as it was", "j<CR>one<CR>k<CR> two<Esc><Esc>", ["3: one"])
check("also if all of its words were taken away and others typed", "j<CR>one<CR>k<CR><C-u>two<Esc><Esc>", ["3: one"])
check("and one goes on with it", "j<CR>one<CR>k<CR> two<Esc><Esc><CR> three<CR>", ["3: one three"])
check("dd deletes it still", "j<CR>one<CR>k<CR> two<Esc><Esc>dd", [])
check("Escape without a change leaves it", "j<CR>one<CR>k<CR><Esc>", ["3: one"])
check("one that was cut off goes on", "j<CR>one<CR>k<CR> two", ["3: (unfinished) one two"])
check("and is one", "ggjj<CR>!<CR>", ["3: one!"], old="comments.md:3: (unfinished) one\n    > One two three. Four five six.\n")
print("comments:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
