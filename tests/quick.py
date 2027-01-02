#!/usr/bin/env python3
"""The scripts that need no terminal, beside each other, with the build of make quick: an answer in seconds after a change.
Each is a fork of this one, and has one editor for all of its orders (pane.ran), so that hardly a program is started.
What needs a terminal, the real program or the speed of the optimised one is in make test, which stands before each merge.
  tests/quick.py [NAME...]"""
import os, pathlib, runpy, sys, time

here = pathlib.Path(__file__).resolve().parent
ALL = "comments front hidden lists look pictures tables whole down round_trip random_keys".split()
WORDS = {"random_keys": ["8", "1"], "round_trip": [str(here.parent)]}
os.environ["MANY"] = "1"
os.environ.setdefault("PHANTOM_MARKDOWN", str(here.parent / "target/debug/phantom-markdown"))

begun, running, bad = time.time(), {}, []
for name in sys.argv[1:] or ALL:
    out = here.parent / "tmp" / f"quick-{name}.txt"
    pid = os.fork()
    if pid == 0:
        to = os.open(out, os.O_WRONLY | os.O_CREAT | os.O_TRUNC)
        os.dup2(to, 1)
        os.dup2(to, 2)
        sys.argv = [str(here / f"{name}.py"), *WORDS.get(name, [])]
        # As python3 would: its folder first, its end is ours.
        runpy.run_path(sys.argv[0], run_name="__main__")
        sys.exit(0)
    running[pid] = name, out
while running:
    pid, status = os.wait()
    name, out = running.pop(pid)
    said = out.read_text().strip().splitlines() or ["said nothing"]
    if status:
        bad.append(name)
        print(*said[-12:], sep="\n")
    print(f"{time.time() - begun:5.1f} s  {name}: {'RED' if status else 'green'}", flush=True)
print(f"quick: {'red: ' + ' '.join(bad) if bad else 'all good'}, in {time.time() - begun:.1f} s")
sys.exit(bool(bad))
