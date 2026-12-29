#!/usr/bin/env python3
"""--run: r on a block for a shell hands it, as it is written, to the program that opened the page. Nothing else does, and
without --run r is what it was. What runs here only keeps what it gets."""
import multiprocessing, re
from pane import Pane, check, done, here

work = here / "tmp/run-a-block"
work.mkdir(parents=True, exist_ok=True)
page, got = work / "page.md", work / "got.txt"

page.write_text("# A page\n\nFirst words.\n\n```sh\nmake build\n  echo 'two words' | wc -l\n```\n\n```python\nprint(1)\n```\n\n- in a list\n\n  ```bash\n  make test\n  ```\n\n```sh\n```\n\nLast words.\n")
was = page.read_text()

def at(line, *how):
    got.unlink(missing_ok=True)
    p = Pane("-M", *how, page)
    p.type(f"{line}G")
    foot = p.until(lambda foot: re.search(r" [2-9]\d*/| 1\d+/", foot))
    p.type("r")
    # Each r gets an answer, and what runs has written its file before it gives one.
    after = p.until(lambda foot: any(w in foot for w in ("it runs in p9", "only to read", "it is refused")))
    p.kill()
    return after, foot, got.read_text() if got.exists() else None

RUN = ("--run", f"cat > '{got}'; echo it runs in p9")
after, foot, had = at(6, *RUN)
check("on a block for a shell the last row says it", "r runs it" in foot, foot)
check("r hands over the block and nothing around it", had == "make build\n  echo 'two words' | wc -l", repr(had))
check("and says what it was told", "it runs in p9" in after, after)
check("in a list without what sets it in", at(17, *RUN)[2] == "make test")
for line, what in ((3, "words"), (11, "another language"), (20, "an empty block")):
    _, foot, had = at(line, *RUN)
    check(f"not on {what}", had is None and "r runs it" not in foot, had, foot)
_, foot, had = at(6)
check("nor when nobody runs it", had is None and "r runs it" not in foot, had, foot)
after, _, _ = at(6, "--run", "echo it is refused >&2; false")
check("a refusal is said", "it is refused" in after, after)
check("the page is as it was", page.read_text() == was)

# What one cannot see does not run, and r says why. Where the page can be changed, r does not turn to Vim's r either.
def alone(n, text, line, how, rows):
    """The last row before and after r, and what was handed over. Each in files of its own, since they run beside each other."""
    page, got = work / f"{n}.md", work / f"{n}.txt"
    page.write_text(text)
    got.unlink(missing_ok=True)
    p = Pane(how, page, "--run", f"cat > '{got}'; echo it runs in p9", rows=rows, cols=140)
    foot = p.type(f"{line}G", 0.3)
    p.type("r", 0.3)
    after = p.until(lambda f: "not run" in f or "it runs" in f, 5)
    p.kill()
    return foot, after, got.read_text() if got.exists() else None

long, many = "# A\n\n```sh\n" + "".join(f"echo {i}\n" for i in range(40)) + "```\n\nend\n", "\n".join(f"echo {i}" for i in range(40))
hidden = {"one that turns the direction": "\u202e", "one with no width": "\u200b", "another blank": "\u00a0", "an escape": "\x1b", "a carriage return": "\r"}
cases = [(f"{how} not with {name} in it", f"# A\n\n```sh\nls{c} -l\n```\n", 4, how, 24, "cannot be seen") for how in ("-M", "-R") for name, c in hidden.items()]
cases += [(f"{how} not one that is longer than the view", long, 10, how, 24, "first line to its last") for how in ("-M", "-R")]
good = [("but in a higher window", long, 10, "-M", 70, many), ("up to its real end", "````sh\ncat <<X\n```\nX\necho all\n````\n", 2, "-M", 24, "cat <<X\n```\nX\necho all"),
        ("in a file with lines as on Windows", "# A\r\n\r\n```sh\r\nls\r\npwd\r\n```\r\n", 4, "-M", 24, "ls\npwd"), ("in a quote", "> ```sh\n> ls > x\n> ```\n", 2, "-M", 24, "ls > x")]
with multiprocessing.get_context("fork").Pool(5) as pool:
    said = pool.starmap(alone, [(n, *c[1:5]) for n, c in enumerate(cases + good)])
for (name, *_, why), (foot, after, had) in zip(cases, said):
    check(name, had is None and "r runs it" not in foot and why in after and "READING" in after, had, foot, after)
for (name, *_, want), (foot, after, had) in zip(good, said[len(cases):]):
    check(name, had == want and "r runs it" in foot, repr(had), foot, after)

# Somebody else changes the block just before the key.
page.write_text("# A\n\n```sh\nls\n```\n")
got.unlink(missing_ok=True)
p = Pane("-M", page, *RUN, cols=140)
p.type("4G")
# In one step, as programs save: written in place it is empty for a moment, and a reader that looks just then goes to its top.
new = page.with_suffix(".new")
new.write_text("# A\n\n```sh\nrm all\n```\n")
new.replace(page)
p.until(lambda foot: "somebody else" in foot)
p.type("r")
check("not right after a change", "look at it" in p.until(lambda foot: "look at it" in foot) and not got.exists(), p.foot())
p.type("r")
p.until(lambda foot: "it runs in p9" in foot)
check("and then it does", got.exists() and got.read_text() == "rm all", p.foot())
p.kill()

# Who runs it takes long: the page comes back.
page.write_text(was)
p = Pane("-M", page, "--run", "cat > /dev/null; exec sleep 14", cols=140)
p.type("6Gr")
check("the page does not wait for ever", "no answer" in p.until(lambda foot: "no answer" in foot, 13), p.foot())
p.type("q")
check("and closes", p.ended())
p.kill()
done("run a block")
