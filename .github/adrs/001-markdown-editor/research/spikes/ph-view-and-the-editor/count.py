# How much of ph view's code and of the editor trial's code is still the same, counted with diff.
# A line counts when it is not empty and not a comment, without the blanks at its ends. For each pair of files,
# "the same" is what diff does not mark as changed. A line with only a closing brace counts too, so the number is a
# little high for a file that was written anew: the second number leaves out lines of under 12 letters.
#   python3 count.py [FOLDER OF PH VIEW'S SOURCE]
import pathlib, subprocess, sys, tempfile
V = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "view/src")
S = pathlib.Path(__file__).resolve().parents[6] / "src"  # counted when it was the trial, at 5a9ec28
PAIRS = [("colours for code", ["code.rs"], ["code.rs"]), ("the terminal", ["term.rs"], ["term.rs"]), ("the page", ["md.rs", "page.rs"], ["page.rs"]),
         ("keys and the screen", ["pager.rs", "main.rs"], ["main.rs"]), ("only in one", ["field.rs", "golden.rs", "mermaid.rs", "print.rs"], ["lists.rs"])]


def code(d, names):
    return [l.strip() for n in names for l in (d / n).read_text().splitlines() if l.strip() and not l.strip().startswith("//")]


def same(a, b):
    with tempfile.TemporaryDirectory() as t:
        x, y = pathlib.Path(t) / "a", pathlib.Path(t) / "b"
        x.write_text("\n".join(a) + "\n"), y.write_text("\n".join(b) + "\n")
        out = subprocess.run(["diff", "-d", x, y], capture_output=True, text=True).stdout.splitlines()
    gone = [l[2:] for l in out if l.startswith("< ")]
    kept = list(a)
    for g in gone:
        kept.remove(g)
    return len(kept), sum(len(l) >= 12 for l in kept)


total = [0, 0, 0, 0]
print("part: ph view / the editor trial / the same by diff / of those with 12 letters or more")
for name, v, s in PAIRS:
    a, b = code(V, v), code(S, s)
    n, long = same(a, b) if name != "only in one" else (0, 0)
    print(f"  {name} ({'+'.join(v)} and {'+'.join(s)}): {len(a)} / {len(b)} / {n} / {long}")
    for i, k in enumerate([len(a), len(b), n, long]):
        total[i] += k
print(f"  all: {total[0]} / {total[1]} / {total[2]} / {total[3]}")
