# A trial: the same pages by Core Text and by Skia, side by side, and how much of them differs.
#   python3 tests/by_skia.py PROGRAM [WITHOUT]    PROGRAM is built with --features skia, and WITHOUT is the program without it, whose pictures have to be the same
import re
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops

here = Path(__file__).resolve().parent.parent
program, without = sys.argv[1], sys.argv[2:]
looks = [("words.md", "words", "95x70", ""), ("tables.md", "tables", "95x60", "j"), ("tables.md", "tables-narrow", "40x90", ""), ("diagrams.md", "diagrams", "95x110", ""),
         ("diagrams.md", "moved", "95x30", "/runs off<CR>k<Right>"), ("mark.md", "mark", "95x16", "jj"), ("tables.md", "table-moved", "40x40", "/Rose<CR><Right><Right>"), ("sequence.md", "sequence", "95x80", ""), ("pictures.md", "pictures", "95x40", "j<CR>what is this?<CR>jj<CR>and this<CR>"),
         ("change.diff", "change", "95x40", "20j<CR>and this<CR>")]
# With the block of the cursor in a word, the line of it while one types, and a selection over several lines.
more = [("words.md", "cursor", "95x40", "jjw"), ("words.md", "typing", "95x40", "jjwi"), ("words.md", "selection", "95x40", "jjwvjjjw")]
out = here / "tmp/by_skia"
out.mkdir(parents=True, exist_ok=True)


def shot(which, page, name, size, keys, read, *by):
    notes, to = out / "notes.txt", out / f"{name}-{which[1]}.png"
    notes.unlink(missing_ok=True)
    to.unlink(missing_ok=True)
    p = subprocess.run([which[0], *read, here / "tests/looks" / page, "--notes", notes, "--keys", keys, "--size", size, *by, "--shot", to], check=False, capture_output=True, text=True)
    assert to.exists(), p.stdout + p.stderr
    return Image.open(to).convert("RGB")


changed = 0
for look in looks + more:
    read = ["-R"] if look in looks else []
    now, skia = shot((program, "now"), *look, read), shot((program, "skia"), *look, read, "--by", "skia")
    if without:
        same = shot((without[0], "without"), *look, read).tobytes() == now.tobytes()
        changed += not same
    far = ImageChops.difference(now, skia)
    most = [max(p) for p in zip(*(c.tobytes() for c in far.split()))]
    side = Image.new("RGB", (now.width * 2 + 20, now.height), "white")
    side.paste(now, (0, 0))
    side.paste(skia, (now.width + 20, 0))
    side.save(out / f"{look[1]}.png")
    print(f"{look[1]:14} {sum(m > 60 for m in most) * 100 / len(most):5.2f}% of the pixels look different, {sum(m > 0 for m in most) * 100 / len(most):5.2f}% differ at all{'' if not without or same else ', and today is not as in the program without Skia'}")
if without:
    print("size: " + ", ".join(f"{Path(p).stat().st_size / 1e6:.1f} MB {how}" for p, how in [(without[0], "without Skia"), (program, "with it")]))
long = out / "long.md"
long.write_text((here / "tests/looks/words.md").read_text() * 90)
for name, p, by in [("without Skia", *(without or [program]), []), ("with it, by Core Text", program, []), ("by Skia", program, ["--by", "skia"])]:
    said = subprocess.run(["/usr/bin/time", "-l", p, "--keys", "<C-d>" * 60 + "G", *by, long], check=False, capture_output=True, text=True).stderr
    print(f"most memory on a page of {len(long.read_text().splitlines())} lines, {name}: {int(re.search(r'(\d+)  maximum resident', said)[1]) / 1e6:.0f} MB")
# From the start of the program to its first picture, in turns.
took = {"without Skia": [], "by Skia": []}
for _ in range(20):
    for name, p, by in [("without Skia", *(without or [program]), []), ("by Skia", program, ["--by", "skia"])]:
        began = time.perf_counter()
        subprocess.run([p, "--keys", "j", *by, here / "tests/looks/words.md"], check=True, capture_output=True)
        took[name].append((time.perf_counter() - began) * 1000)
for name, all_of_it in took.items():
    print(f"the program from its start to the first picture, {name}: {min(all_of_it):.1f} and {sorted(all_of_it)[10]:.1f} ms")
raise SystemExit(changed > 0)
