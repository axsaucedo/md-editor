# What pages look like, against the pictures in tests/looks. A letter may differ a little, as between versions of macOS.
#   python3 tests/look.py          LOOK=write python3 tests/look.py takes how it is now, and then one looks at them
import os, subprocess
from pane import here

# The page, the picture, its size and the keys before it.
looks = [("words.md", "words", "95x70", ""), ("tables.md", "tables", "95x60", "j"), ("tables.md", "tables-narrow", "40x90", ""), ("diagrams.md", "diagrams", "95x110", ""),
         ("diagrams.md", "moved", "95x30", "/runs off<CR>k<Right>"), ("mark.md", "mark", "95x16", "jj"), ("tables.md", "table-moved", "40x40", "/Rose<CR><Right><Right>"), ("sequence.md", "sequence", "95x80", ""), ("pictures.md", "pictures", "95x40", "j<CR>what is this?<CR>jj<CR>and this<CR>"),
         ("change.diff", "change", "95x40", "20j<CR>and this<CR>")]
bad, folder = 0, here / "tests/looks"
for page, name, size, keys in looks:
    notes, picture = here / "tmp/look.notes.txt", folder / f"{name}.png"
    notes.unlink(missing_ok=True)
    how = "--shot" if os.environ.get("LOOK") == "write" else "--same"
    p = subprocess.run([here / "target/release/md-editor", "-R", folder / page, "--notes", notes, "--keys", keys, "--size", size, how, picture], capture_output=True, text=True, timeout=60)
    if p.returncode:
        bad += 1
        print(f"{name}: {p.stdout.splitlines()[-1:]} {p.stderr[-300:]}")
print(f"{len(looks)} looks, {bad} bad")
raise SystemExit(bad > 0)
