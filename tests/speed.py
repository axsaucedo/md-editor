# From a key to the last byte of the new screen, through a real terminal line. Run it with nothing else going on.
#   python3 tests/speed.py [LINES]
import os, random, select, subprocess, sys, time
from pane import Pane, here

lines = int(sys.argv[1]) if len(sys.argv) > 1 else 600
page = (here / "sample/page.md").read_text()
f = here / "tmp/speed.md"
f.write_text((page + "\n") * (lines // page.count("\n") + 1))
p = Pane(f)
r = random.Random(1)


def press(k):
    start, got = time.perf_counter(), b""
    os.write(p.fd, k.encode())
    while b"\x1b[?2026l" not in got:
        if not select.select([p.fd], [], [], 2)[0]:
            break
        got += os.read(p.fd, 1 << 16)
    end = time.perf_counter()
    while select.select([p.fd], [], [], 0.004)[0]:
        os.read(p.fd, 1 << 16)
    return (end - start) * 1000


def tell(what, ms):
    ms.sort()
    good = ms[len(ms) * 95 // 100] < 16
    print(f"ok {what}, half of {len(ms)} keys: {ms[len(ms) // 2]:.1f} ms")
    print(f"{'ok' if good else 'WRONG'} {what}, 95 of 100: {ms[len(ms) * 95 // 100]:.1f} ms")
    print(f"{what}, the slowest: {ms[-1]:.1f} ms")
    return good


good = tell("moving", [press(r.choice("jjjjkkwwbel")) for _ in range(300)])
press("o")
good &= tell("typing", [press(r.choice("abcdefghij  *")) for _ in range(400)])
print("memory", subprocess.run(["ps", "-o", "rss=", "-p", str(p.pid)], capture_output=True, text=True).stdout.strip(), "KB")
p.close()
sys.exit(not good)
