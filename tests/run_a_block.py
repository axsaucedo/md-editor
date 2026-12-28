#!/usr/bin/env python3
"""--run: r on a block for a shell hands it, as it is written, to the program that opened the page. Nothing else does, and
without --run r is what it was. What runs here only keeps what it gets."""
import sys
from pane import Pane, here

work = here / "tmp/run-a-block"
work.mkdir(parents=True, exist_ok=True)
page, got = work / "page.md", work / "got.txt"
bad = 0

def check(what, ok, *more):
    global bad
    if not ok:
        bad += 1
        print(what + ":", *more)

page.write_text("# A page\n\nFirst words.\n\n```sh\nmake build\n  echo 'two words' | wc -l\n```\n\n```python\nprint(1)\n```\n\n- in a list\n\n  ```bash\n  make test\n  ```\n\n```sh\n```\n\nLast words.\n")
was = page.read_text()

def at(line, *how):
    got.unlink(missing_ok=True)
    p = Pane("-M", *how, page)
    p.type(f"{line}G")
    foot = p.foot()
    p.type("r")
    return p, foot, got.read_text() if got.exists() else None

RUN = ("--run", f"cat > '{got}'; echo it runs in p9")
p, foot, had = at(6, *RUN)
check("on a block for a shell the last row says it", "r runs it" in foot, foot)
check("r hands over the block and nothing around it", had == "make build\n  echo 'two words' | wc -l", repr(had))
check("and says what it was told", "it runs in p9" in p.foot(), p.foot())
check("in a list without what sets it in", at(17, *RUN)[2] == "make test")
for line, what in ((3, "words"), (11, "another language"), (20, "an empty block")):
    _, foot, had = at(line, *RUN)
    check(f"not on {what}", had is None and "r runs it" not in foot, had, foot)
_, foot, had = at(6)
check("nor when nobody runs it", had is None and "r runs it" not in foot, had, foot)
p, _, _ = at(6, "--run", "echo it is refused >&2; false")
check("a refusal is said", "it is refused" in p.foot(), p.foot())
check("the page is as it was", page.read_text() == was)
print("run a block:", "all good" if not bad else f"{bad} wrong")
sys.exit(bad > 0)
