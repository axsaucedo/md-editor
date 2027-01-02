# Pictures come only from the folder of the page or below, of a known kind and not too large. One from elsewhere waits to be opened.
from pane import here, ran

home, bad = here / "tmp/pictures", 0
(home / "in").mkdir(parents=True, exist_ok=True)
square = (here / "tests/looks/square.png").read_bytes()
for name in ("in/a.png", "../pictures-far.png", "in/a.txt"):
    (home / name).write_bytes(square)
with open(home / "in/huge.png", "wb") as f:
    f.write(square)
    f.truncate(30 << 20)
for name, to in (("in/link.png", home / "../pictures-far.png"), ("in/endless.png", "/dev/zero")):
    (home / name).unlink(missing_ok=True)
    (home / name).symlink_to(to)


def high(leads, keys=""):
    """How high the page is: a picture of 120 dots makes it higher than a line of words."""
    (home / "page.md").write_text(f"![a square]({leads})\n")
    p = ran("-R", home / "page.md", "--keys", "j" + keys, "--trace")
    return float(next(l for l in reversed(p.stdout.splitlines()) if l.startswith("=")).split("\t")[-2])


for leads, keys, shown in (("in/a.png", "", True), ("in/a.txt", "", False), ("in/huge.png", "", False), ("in/endless.png", "", False), ("../pictures-far.png", "", False), ("in/link.png", "", False),
                           (str(here / "tests/looks/square.png"), "", False), ("../pictures-far.png", "<Down><CR>", True), (str(here / "tests/looks/square.png"), "<Down><CR>", True)):
    h = high(leads, keys)
    if (h > 190) != shown:
        bad += 1
        print(f"{leads} {keys}: the page is {h} high")
# A GIF that is opened by itself is a page with only that picture, whatever its name. No key writes it.
gif = (here / "tests/looks/moves.gif").read_bytes()
for name in ("film.gif", "a film (1) [b].GIF"):
    (home / name).write_bytes(gif)
    (home / "in/link.gif").unlink(missing_ok=True)
    (home / "in/link.gif").symlink_to(home / name)
    (home / "page.md").write_text(f"![a film](<{name}>)\n")
    want = ran("-M", home / "page.md", "--keys", "j", "--trace").stdout.splitlines()[0].split("\t")[-2]
    for file in (home / name, home / "in/link.gif"):
        for how in (["-M"], ["-R"]):
            p = ran(*how, file, "--keys", "jixdd:w!<CR>:w!<C-j>", "--trace", "--notes", home / "notes.txt")
            rows = [l.split("\t") for l in p.stdout.splitlines() if l.startswith("=\t")]
            if p.returncode or rows[0][-2] != want or (home / name).read_bytes() != gif:
                bad += 1
                print(f"{file.name} {how}: {p.returncode} {rows[:1]} and not {want} high, {p.stderr[:200]}")
# Where one only reads, no end of a command writes: Ctrl-J is one too, as Enter is.
words = "# one two\n"
for end in ("<CR>", "<C-j>"):
    (home / "page.md").write_text(words)
    ran("-M", home / "page.md", "--keys", f":s/one/ONE/{end}:w!{end}", "--notes", home / "notes.txt")
    if (home / "page.md").read_text() != words:
        bad += 1
        print(f"with {end} a command changed a page that is only to read")
print("pictures:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
