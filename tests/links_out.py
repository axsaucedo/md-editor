#!/usr/bin/env python3
"""--links app=COMMAND: a link to app:... hands its address to the program that opened the page, which says what became of it.
Links of other schemes, and all of them without --links, are refused as before. What runs here only keeps what it gets."""
from pane import Pane, check, done, here

work = here / "tmp/links-out"
work.mkdir(parents=True, exist_ok=True)
page, got = work / "page.md", work / "got.txt"
page.write_text("# A page\n\nSee [the card](app:card/q4d) first.\n\nThen [another](other:x).\n")
was = page.read_text()

def enter(tabs, *how):
    got.unlink(missing_ok=True)
    p = Pane("-M", *how, page, cols=140)
    p.type("\t" * tabs, 0.3)
    p.type("\r")
    foot = p.until(lambda f: any(w in f for w in ("not opened", "card is open", "no such card")))
    p.kill()
    return foot, got.read_text() if got.exists() else None

LINKS = ("--links", f"app=cat > '{got}'; echo the card is open")
foot, had = enter(1, *LINKS)
check("the address goes to who opened the page, as it is written", had == "app:card/q4d", repr(had), foot)
check("and the last row says what came of it", "the card is open" in foot, foot)
foot, _ = enter(1, "--links", "app=echo no such card >&2; false")
check("a refusal is said", "no such card" in foot, foot)
foot, had = enter(2, *LINKS)
check("another scheme is refused", had is None and "not opened" in foot, had, foot)
foot, had = enter(1)
check("and this one too when nobody takes it", had is None and "not opened" in foot, had, foot)
check("the page is as it was", page.read_text() == was)
done("links out")
