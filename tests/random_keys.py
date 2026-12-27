# Types random keys into the page and says when the cursor stands on something that is not shown, when its
# place on the page does not lead back to its place in the file, or when the program falls over. The keys come from a seed, so a run can be done again.
#   python3 tests/check.py [RUNS] [SEED] [PAGE...]
import os, pathlib, random, re, subprocess, sys

here = pathlib.Path(__file__).resolve().parent.parent
runs, seed = int((sys.argv + ["60"])[1]) if len(sys.argv) > 1 else 60, int(sys.argv[2]) if len(sys.argv) > 2 else 1
pages = sys.argv[3:] or [str(here / "sample/page.md")]
moves = "h j k l w b e 0 $ ^ gg G { } gj gk 3j 2k 5l fe ta ; , % n * W B E ge <C-d> <C-u> <Tab> <S-Tab> <Down> <Up> /the<CR> 7|".split()
edits = ["x", "dw", "dd", "cwnew<Esc>", "ihello <Esc>", "a**b**<Esc>", "o- item<Esc>", "Onew<CR><CR>two<Esc>", "A more<Up><Down> x<Esc>", "u", "u", "<C-r>", ".", "p", "P", "yy", "J", "D", "o```sh<CR>ls<CR>```<Esc>",
         "ciw[a](b)<Esc>", "vlld", "Vjd", "v3jy", "<C-v>jlx", "o# T<Esc>", "o<Esc>", "i<CR><Esc>", "a`c`<BS><BS><Esc>", "r-", "~", "dj", "d}", "I> <Esc>", "I  <Esc>", "xp", "a é日本 <Esc>", "viw<CR>note<CR>", "<CR>more<CR>", "V<CR>all<Esc>", "]c", "[c", "]l"]
# What a link opens outside is only written down: this must never open anything on somebody's screen.
opened = here / "tmp/check-opened.txt"
opened.unlink(missing_ok=True)
(here / "tmp/check-open.sh").write_text(f"#!/bin/sh\necho \"$1\" >> '{opened}'\n")
(here / "tmp/check-open.sh").chmod(0o755)
os.environ["PH_VIEW_OPEN"] = str(here / "tmp/check-open.sh")
bad = 0
for n in range(runs):
    r = random.Random(f"{seed}/{n}")
    page = pages[n % len(pages)]
    keys = "".join(r.choice(moves if r.random() < 0.65 else edits) for _ in range(120))
    (here / "tmp/check.notes.txt").unlink(missing_ok=True)
    p = subprocess.run([here / "target/release/md-editor", page, "--keys", keys, "--marks", r.choice(["one", "paragraph", "typing"]), "--notes", here / "tmp/check.notes.txt", "--size", f"{r.choice([60, 100, 140])}x30"], capture_output=True, text=True, timeout=120)
    last = (p.stdout.strip().splitlines() or [""])[-1]
    hidden = re.search(r"hidden 0 times, beside its place 0 times", last)
    if p.returncode or not hidden:
        bad += 1
        print(f"run {n} of {page}: exit {p.returncode}\n  {(p.stderr.strip().splitlines() or p.stdout.strip().splitlines() or ['nothing'])[:3]}\n  {keys}")
print(f"{runs} runs, {bad} bad")
