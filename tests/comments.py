# Comments, with the keys that a hand types. Each of the first ones went wrong in the owner's hands, on their page.
#   python3 tests/comments.py          PHANTOM_MARKDOWN=another/build shows that they fail there
import re
from pane import here, ran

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
    p = ran(how, f, "--notes", notes, "--keys", keys, "--out", out)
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
# C comments on the whole page, from everywhere, and it stays one also when the page is read again or changes.
for name, keys, had in (("while one reads", "Call<CR>", ["16: all"]), ("on the row of a comment", "j<CR>one<CR>kCall<CR>", ["3: one", "16: all"]), ("twice", "Cone<CR>ggCtwo<CR>", ["16: one", "16: two"]), ("and nothing", "C<CR>", [])):
    for how in ("-R", "-M"):
        check(f"C {name} with {how}", keys, had, how=how)
check("C in normal mode where nothing can change", "jlCall<CR>", ["16: all"], how="-M")
# The same in normal mode, as in ph edit, and Vim's own C is c$ there. A letter that waits for one still gets it.
for name, keys, had in (("in normal mode", "i<Esc>Call<CR>", ["16: all"]), ("on the row of a comment in normal mode", "i<Esc>j<CR>one<CR>kCall<CR>", ["3: one", "16: all"]), ("in normal mode and nothing", "i<Esc>C<CR>", []), ("and dropped again, then Vim goes on", "i<Esc>Cx<Esc><Esc>gg", []), ("is found by f", "i<Esc>fC", [])):
    check(f"C {name}", keys, had)
check("c$ changes to the end of the line", "i<Esc>:3<CR>wc$end<Esc>", [], page.replace("**One two three.** Four five six.", "**One end"))
whole = after("Call<CR>")[2]
if not whole.endswith("comments.md:16: all\n    > On the whole page\n"):
    bad += 1
    print("a comment on the whole page says so in the file:", repr(whole))
check("opened again and changed", "]c<CR> more<CR>", ["16: all more"], old=whole)
check("the page grows at its end", "Call<CR>ggi<Esc>Gonew<Esc>gg]c<CR> x<CR>", ["17: all x"], page + "new\n")
check("and at its top", "Call<CR>ggi<Esc>Onew<Esc>]c<CR> x<CR>", ["17: all x"], "new\n" + page)
unseen = "word\n\n<!-- a -->\n"
heads = after("Cone<CR>Ctwo<CR>:1<CR>j<CR> x<CR>", unseen)[1]
if heads != ["3: one x", "3: two"]:
    bad += 1
    print("two at an end that nobody sees do not stand in their order:", heads)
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
# A change that is cut off, as by a closed pane, keeps the finished words in the file until one says what becomes of it.
cut = after("j<CR>one<CR>k<CR> two<Esc>")[2]
check("a change cut off", "j<CR>one<CR>k<CR> two<Esc>", ["3: (unfinished) one two"])
if "(in place of) one\n" not in cut:
    bad += 1
    print("the finished words are in no file any more:", repr(cut))
check("opened again, twice brings the old one back", "jj<CR><Esc><Esc>", ["3: one"], old=cut)
check("also if one goes on typing", "jj<CR> three<Esc><Esc>", ["3: one"], old=cut)
check("and Enter finishes the change", "jj<CR><CR>", ["3: one two"], old=cut)
check("cut off twice", "jj<CR> three<Esc>", ["3: (unfinished) one two three"], old=cut)
for keys, stays in (("jj<CR> three<Esc>", True), ("jj<CR><Esc>", True), ("jj<CR><CR>", False), ("jj<CR><Esc><Esc>", False)):
    now = after(keys, old=cut)[2]
    if ("(in place of) one\n" in now) != stays or now.count("in place of") > 1:
        bad += 1
        print(f"{keys}: the finished words are {'not ' if stays else ''}there still:", repr(now))
new = after("j<CR>one<Esc>")[2]
check("a new one cut off is still that after a look at it", "jj<CR><Esc>", ["3: (unfinished) one"], old=new)
if "in place of" in new:
    bad += 1
    print("a new one is in the place of nothing:", repr(new))
check("Escape without a change leaves it", "j<CR>one<CR>k<CR><Esc>", ["3: one"])
check("one that was cut off goes on", "j<CR>one<CR>k<CR> two", ["3: (unfinished) one two"])
check("and is one", "ggjj<CR>!<CR>", ["3: one!"], old="comments.md:3: (unfinished) one\n    > One two three. Four five six.\n")
print("comments:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
