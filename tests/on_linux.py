# The page by Skia with the free fonts, on Linux and on the Mac: whether both have each letter at the same place and draw the same.
#   python3 tests/on_linux.py draw FONTS OUT     fetches the fonts into FONTS, and writes the places and the pictures into OUT
#   python3 tests/on_linux.py beside MAC LINUX OUT    compares 2 such folders, and puts their pictures side by side into OUT
import hashlib
import os
import subprocess
import sys
import urllib.parse
import urllib.request
from pathlib import Path

from PIL import Image, ImageChops

here = Path(__file__).resolve().parent.parent
GOOGLE = "https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/"
# All under the SIL Open Font License 1.1, from their official repositories at 1 commit, each with the sum that git has for it.
FONTS = [("Inter", GOOGLE + "inter/Inter[opsz,wght].ttf", "047c92f6e2212473dc436020afed689527076d44"),
         ("Inter-Italic", GOOGLE + "inter/Inter-Italic[opsz,wght].ttf", "c177578428248f08eedcc60e292acc6f414c2167"),
         ("JetBrainsMono", GOOGLE + "jetbrainsmono/JetBrainsMono[wght].ttf", "aa310be8b717fe3774f9444dd89d5f4101cc6d10"),
         ("JetBrainsMono-Italic", GOOGLE + "jetbrainsmono/JetBrainsMono-Italic[wght].ttf", "5210f7350c95eef62d53de85b5953f4d5ff022ec"),
         ("NotoSansArabic", GOOGLE + "notosansarabic/NotoSansArabic[wdth,wght].ttf", "f1d01edce4ebaedcbe9a06fc75fec07b304ec3df"),
         ("NotoSansSC", GOOGLE + "notosanssc/NotoSansSC[wght].ttf", "fb0637bafbcd804fe32152370a1225990745b4bc"),
         ("Noto-COLRv1", "https://raw.githubusercontent.com/googlefonts/noto-emoji/3f09871afd5de7289104b2feb6192f5c196af32a/2D/fonts/Noto-COLRv1.ttf", "d1c82373d26e6949d81bbaefa4323f1e19f77262")]
# Page, name, size in cells, keys, and whether it is only read: the 13 of tests/by_skia.py.
LOOKS = [("words.md", "words", "95x70", "", 1), ("tables.md", "tables", "95x60", "j", 1), ("tables.md", "tables-narrow", "40x90", "", 1), ("diagrams.md", "diagrams", "95x110", "", 1),
         ("diagrams.md", "moved", "95x30", "/runs off<CR>k<Right>", 1), ("mark.md", "mark", "95x16", "jj", 1), ("tables.md", "table-moved", "40x40", "/Rose<CR><Right><Right>", 1), ("sequence.md", "sequence", "95x80", "", 1),
         ("pictures.md", "pictures", "95x40", "j<CR>what is this?<CR>jj<CR>and this<CR>", 1), ("change.diff", "change", "95x40", "20j<CR>and this<CR>", 1),
         ("words.md", "cursor", "95x40", "jjw", 0), ("words.md", "typing", "95x40", "jjwi", 0), ("words.md", "selection", "95x40", "jjwvjjjw", 0)]


def draw(fonts, out):
    fonts.mkdir(parents=True, exist_ok=True)
    out.mkdir(parents=True, exist_ok=True)
    for name, url, sum_of_it in FONTS:
        to = fonts / f"{name}.ttf"
        if not to.exists():
            with urllib.request.urlopen(urllib.parse.quote(url, safe=":/")) as r:
                to.write_bytes(r.read())
        data = to.read_bytes()
        assert hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() == sum_of_it, f"{name} is another file than the one we know"
    env = {**os.environ, "MD_FONTS": str(fonts), "MD_PLACES": str(out / "places.txt")}
    cargo = ["cargo", "--quiet"]
    rest = ["--release", "--locked", "--features", "skia", "--manifest-path", here / "Cargo.toml"]
    subprocess.run([*cargo, "test", *rest, "--lib", "--", "--ignored", "write_them_down"], check=True, env=env)
    subprocess.run([*cargo, "build", *rest], check=True, env=env)
    program = Path(os.environ.get("CARGO_TARGET_DIR", here / "target")) / "release/phantom-markdown"
    for page, name, size, keys, read in LOOKS:
        notes, to = out / "notes.txt", out / f"{name}.png"
        notes.unlink(missing_ok=True)
        to.unlink(missing_ok=True)
        p = subprocess.run([program, *(["-R"] if read else []), here / "tests/looks" / page, "--notes", notes, "--keys", keys, "--size", size, "--by", "skia", "--shot", to], check=False, capture_output=True, text=True, env=env)
        assert to.exists(), p.stdout + p.stderr
        notes.unlink(missing_ok=True)
    print(f"{len((out / 'places.txt').read_text().splitlines())} places and {len(LOOKS)} pictures are in {out}. The program has {program.stat().st_size / 1e6:.1f} MB")


def beside(mac, linux, out):
    out.mkdir(parents=True, exist_ok=True)
    places = [{tuple(w[:3]): [float(v) for v in w[3:]] for w in map(str.split, (f / "places.txt").read_text().splitlines())} for f in (mac, linux)]
    both = places[0].keys() & places[1].keys()
    only = len(places[0].keys() ^ places[1].keys())
    far = {k: max(abs(a - b) for a, b in zip(places[0][k], places[1][k])) for k in both}
    off = [k for k in both if far[k] > 1]
    print(f"{len(both)} places, {only} on only 1 of the 2, {len(off)} more than 1 pixel apart, at most {max(far.values()):.2f} {sorted(off)[:5]}")
    bad = only + len(off)
    for _, name, *_ in LOOKS:
        a, b = (Image.open(f / f"{name}.png").convert("RGB") for f in (mac, linux))
        if a.size != b.size:
            print(f"{name}: {a.size} and {b.size}")
            bad += 1
            continue
        most = [max(p) for p in zip(*(c.tobytes() for c in ImageChops.difference(a, b).split()))]
        seen = sum(m > 60 for m in most) * 100 / len(most)
        bad += seen > 0.1
        side = Image.new("RGB", (a.width * 2 + 20, a.height), "white")
        side.paste(a, (0, 0))
        side.paste(b, (a.width + 20, 0))
        side.save(out / f"{name}.png")
        print(f"{name:14} {seen:5.2f}% of the pixels look different, {sum(m > 0 for m in most) * 100 / len(most):5.2f}% differ at all")
    return bad


what, *folders = sys.argv[1:]
folders = [Path(f).resolve() for f in folders]
sys.exit(min(1, beside(*folders)) if what == "beside" else draw(*folders))
