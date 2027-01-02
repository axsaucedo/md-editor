"""Makes the film of the README, docs/film.webp, from the real program: python3 docs/film.py

A step is what the line under the picture says, the keys it adds, and how long it stays in ms. The program draws the page after all keys so far, without a terminal. Keys in a list are typed one after the other, with a picture for each.
"""
import os, pathlib, shutil, subprocess, sys
from PIL import Image, ImageDraw, ImageFont

ROOT = pathlib.Path(__file__).resolve().parents[1]
TMP = ROOT / "tmp/film"
WIDTH, BAR, TYPED = 1000, 48, 90

STEPS = [
    ("A Markdown page in the terminal", [""], 2800),
    ("j   goes from paragraph to paragraph", ["j"], 1300),
    ("Tab   goes to the next link", ["<Tab>"], 1700),
    ("Escape   leaves the link", ["<Esc>"], 900),
    ("Enter   begins a comment on the paragraph", ["<CR>", *"Who waters in August?"], 900),
    ("Enter   finishes it", ["<CR>"], 1700),
    ("/seeds   finds a word, as in Vim", ["/seeds<CR>"], 1500),
    ("i   edits, and the marks of Markdown show", ["i"], 2200),
    ("The word is changed", [*["<Del>"] * 5, *"bulbs"], 1100),
    ("Escape   and the page looks finished again", ["<Esc>", "<Esc>"], 2400),
    (":w   saves it, as plain Markdown", [":w<CR>"], 2600),
]

def font(size):
    for f in ("/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"):
        if os.path.exists(f):
            return ImageFont.truetype(f, size)
    return ImageFont.load_default(size)

def draw(keys):
    """The page after these keys, always from a fresh copy."""
    shutil.copy(ROOT / "docs/film.md", TMP / "film.md")
    (TMP / "film.notes.txt").unlink(missing_ok=True)
    subprocess.run([ROOT / "target/release/phantom-markdown", "-R", "film.md", "--notes", "film.notes.txt", "--keys", keys, "--size", "95x40", "--shot", "shot.png"], cwd=TMP, env={**os.environ, "XDG_STATE_HOME": str(TMP / "state")}, check=True, capture_output=True, timeout=60)
    return Image.open(TMP / "shot.png").convert("RGB")

TMP.mkdir(parents=True, exist_ok=True)
keys, frames, times, letters = "", [], [], font(24)
for says, typed, stays in STEPS:
    for i, key in enumerate(typed):
        keys += key
        shot = draw(keys)
        height = WIDTH * shot.height // shot.width
        frame = Image.new("RGB", (WIDTH, height + BAR), "#1c1430")
        frame.paste(shot.resize((WIDTH, height), Image.LANCZOS))
        ImageDraw.Draw(frame).text((68, height + 9), says, font=letters, fill="#f1eaff")
        frames.append(frame)
        times.append(stays if i == len(typed) - 1 else TYPED)
# The last step says that it is saved, so it has to be.
if "**bulbs**" not in (TMP / "film.md").read_text():
    sys.exit("the page was not saved")
out = ROOT / "docs/film.webp"
frames[0].save(out, save_all=True, append_images=frames[1:], duration=times, loop=0, quality=80, method=6)
print(f"docs/film.webp: {len(frames)} pictures, {sum(times) / 1000} s, {out.stat().st_size // 1024} KB")
