# How much of ph view's code and of the editor trial's code is still the same, line by line.
# A line counts when it is not empty and not a comment. "Same" is: 12 letters or more, and word for word in the other program.
#   python3 count.py [FOLDER OF PH VIEW'S SOURCE]
import pathlib, sys, re
V = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "view/src"); S = pathlib.Path(__file__).resolve().parent.parent / "one-page/src"
def code(p):
    return [l.strip() for l in p.read_text().splitlines() if l.strip() and not l.strip().startswith("//")]
vall = {}
for p in sorted(V.glob("*.rs")):
    for l in code(p): vall.setdefault(l, p.name)
sall = set()
for p in sorted(S.glob("*.rs")):
    sall.update(code(p))
print("view files: lines / code lines / code lines of 12+ letters that the editor trial also has")
tv = [0,0,0,0]
for p in sorted(V.glob("*.rs")):
    c = code(p); long = [l for l in c if len(l) >= 12]; sh = [l for l in long if l in sall]
    n = len(p.read_text().splitlines()); print(f"  {p.name}: {n} / {len(c)} / {len(long)} / {len(sh)}")
    for i, x in enumerate([n, len(c), len(long), len(sh)]): tv[i] += x
print("  total", tv)
print("editor files: lines / code / code 12+ / of those in view, and where from")
ts = [0,0,0,0]
for p in sorted(S.glob("*.rs")):
    c = code(p); long = [l for l in c if len(l) >= 12]; sh = [l for l in long if l in vall]
    src = {}
    for l in sh: src[vall[l]] = src.get(vall[l], 0) + 1
    n = len(p.read_text().splitlines()); print(f"  {p.name}: {n} / {len(c)} / {len(long)} / {len(sh)} {src}")
    for i, x in enumerate([n, len(c), len(long), len(sh)]): ts[i] += x
print("  total", ts)
