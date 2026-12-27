# Every Markdown file under the folders given, as a copy: saved without a change it is the same to the byte, and with
# one letter typed in the middle it has that letter more and nothing else.
#   python3 tests/round_trip.py FOLDER...
import pathlib, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

here = pathlib.Path(__file__).resolve().parent.parent
box = here / "tmp/round"
shutil.rmtree(box, ignore_errors=True)
box.mkdir(parents=True)
skip = {"node_modules", "target", ".git", "tmp", "worktrees", ".venv"}
files = [p for d in sys.argv[1:] for p in sorted(pathlib.Path(d).rglob("*.md")) if p.is_file() and not skip & set(p.relative_to(d).parts)]


def one(job):
    n, page = job
    was, f = page.read_bytes(), box / f"{n}.md"
    line = was.count(b"\n") // 2 + 1
    said = []
    for keys, more in ((":w<CR>", 0), (f"{line}GiQ<Esc>:w<CR>", 1)):
        f.write_bytes(was)
        p = subprocess.run([here / "target/release/md-editor", f, "--keys", keys], capture_output=True, text=True, timeout=120)
        now = f.read_bytes()
        at = next((i for i, (a, b) in enumerate(zip(was, now)) if a != b), len(was))
        if p.returncode or len(now) != len(was) + more or (more and now[:at] + now[at + 1:] != was) or (not more and now != was):
            said.append(f"{page} with {keys}: {p.stderr[-200:]} {len(was)} and {len(now)} bytes")
    return said


with ThreadPoolExecutor(6) as pool:
    bad = [s for said in pool.map(one, enumerate(files)) for s in said]
print("\n".join(bad[:10]))
print(f"{len(files)} files, {len(bad)} bad")
sys.exit(bool(bad))
