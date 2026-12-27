# Pictures come only from the folder of the page or below, of a known kind and not too large. One from elsewhere waits to be opened.
import subprocess
from pane import here, program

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
    p = subprocess.run([program, "-R", home / "page.md", "--keys", "j" + keys, "--trace"], capture_output=True, text=True, timeout=20)
    return float(next(l for l in reversed(p.stdout.splitlines()) if l.startswith("=")).split("\t")[-1])


for leads, keys, shown in (("in/a.png", "", True), ("in/a.txt", "", False), ("in/huge.png", "", False), ("in/endless.png", "", False), ("../pictures-far.png", "", False), ("in/link.png", "", False),
                           (str(here / "tests/looks/square.png"), "", False), ("../pictures-far.png", "<Down><CR>", True), (str(here / "tests/looks/square.png"), "<Down><CR>", True)):
    h = high(leads, keys)
    if (h > 140) != shown:
        bad += 1
        print(f"{leads} {keys}: the page is {h} high")
print("pictures:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
