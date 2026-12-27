# From a key to the picture, from outside: a real pty of 16 by 33 pixel cells, the key is written, and the clock stops when the last
# byte of the next whole picture has come (the end of the held-back frame, ESC[?2026l). Both programs hand their pixels over as a file,
# so this script reads that file as a terminal would, after the clock has stopped. Not in the number: the terminal's own reading and drawing.
#   python3 measure.py e2d|e2d-now|s1 short|long type|move [GAP_MS] [--rest SECONDS] [--glide]
import base64, fcntl, json, os, pathlib, pty, re, select, shutil, signal, struct, subprocess, sys, termios, time

here = pathlib.Path(__file__).resolve().parent
which, page, kind = sys.argv[1:4]
gap = int(sys.argv[4]) / 1000 if len(sys.argv) > 4 and sys.argv[4].isdigit() else 0.12
rest = int(sys.argv[sys.argv.index("--rest") + 1]) if "--rest" in sys.argv else 0
cols, rows = 120, 40
src = here / "para.md" if page == "short" else pathlib.Path("GETTING-STARTED.md")
copy = here / "tmp" / f"measure-{which}-{page}.md"
shutil.copy(src, copy)
# e2d-now is a copy of the engine with now.patch, which answers a key at once.
e2d = here / ("tmp/e2d" if which == "e2d" else "tmp/engine/target/release/e2d")
cmd = [str(e2d), str(here / "edit.js"), str(copy)] + (["glide"] if "--glide" in sys.argv else []) if which != "s1" else [str(here.parent / "one-page/target/release/one-page"), str(copy)]

pid, fd = pty.fork()
if pid == 0:
    fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * 16, rows * 33))
    os.execv(cmd[0], cmd)
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * 16, rows * 33))

seen = b""       # all that came since the last key
done = 0         # how far the questions in it are answered
def read(wait):
    """One read. The time of its arrival, or None when nothing came in that time. An empty read is the end."""
    global seen, done
    if not select.select([fd], [], [], wait)[0]:
        return None
    try:
        b = os.read(fd, 1 << 16)
    except OSError:
        b = b""
    at = time.perf_counter()
    if not b:
        raise EOFError
    seen += b
    for m in re.finditer(rb"\x1b\[16t|\x1b_Ga=q[^\x1b]*\x1b\\|\x1b\[c|\x1b_Ga=T[^;\x1b]*S=(\d+)[^;\x1b]*;([^\x1b]*)\x1b\\|\x1b_Ga=T[^;\x1b]*;([^\x1b]*)\x1b\\", seen[done:]):
        t = m.group(0)
        if t == b"\x1b[16t": os.write(fd, b"\x1b[6;33;16t")
        elif t.startswith(b"\x1b_Ga=q"): os.write(fd, b"\x1b_Gi=1;OK\x1b\\")
        elif t == b"\x1b[c": os.write(fd, b"\x1b[?62;c")
        else:
            try: open(base64.b64decode(m.group(2) or m.group(3)), "rb").read(int(m.group(1) or 1 << 26))
            except OSError: pass
        last = m.end()
    else:
        last = None
    ends = [m.end() for m in re.finditer(rb"\x1b\[16t|\x1b\[c|\x1b\\", seen[done:])]
    if ends: done += max(ends)
    return at

def quiet(wait=0.25, most=5):
    until = time.perf_counter() + most
    try:
        while time.perf_counter() < until and read(wait) is not None: pass
    except EOFError: pass

def key(k, measure=True):
    """Write a key, and the milliseconds until the picture after it is whole. None if none came in half a second."""
    global seen, done
    seen, done = b"", 0
    t0 = time.perf_counter()
    os.write(fd, k)
    took = None
    while time.perf_counter() - t0 < 0.5:
        at = read(0.5 - (time.perf_counter() - t0))
        if at is None: break
        if b"\x1b[?2026l" in seen:
            took = (at - t0) * 1000
            break
    return took

quiet(0.6, 8)
for k in ("j" * 70 if page == "long" else "jj"):
    key(k.encode()); quiet(0.03, 1)
if kind == "type":
    key(b"l" * 1); key(b"i"); quiet()
    keys = [c.encode() for c in ("the quick brown fox jumps over it " * 4)[:100]]
else:
    import random
    r = random.Random(7)
    keys = [r.choice("llllhhjk").encode() for _ in range(100)]
quiet()
load = os.getloadavg()[0]
ps = lambda what: subprocess.run(["ps", "-o", what + "=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
cpu = lambda: sum(float(x) * 60 ** i for i, x in enumerate(reversed(ps("time").replace("-", ":").split(":"))))
times, none, before = [], 0, cpu()
for k in keys:
    start = time.perf_counter()
    t = key(k)
    if t is None: none += 1
    else: times.append(t)
    # Go on reading until the next key is due, so that the pictures of a glide are taken as a terminal takes them.
    while time.perf_counter() - start < gap:
        try:
            read(max(0, gap - (time.perf_counter() - start)))
        except EOFError: break
quiet()
spent = cpu() - before
times.sort()
out = {"which": which, "page": page, "kind": kind, "gap_ms": round(gap * 1000), "keys": len(keys), "no_picture": none, "half": round(times[len(times) // 2], 1), "p95": round(times[int(len(times) * 0.95)], 1), "slowest": round(times[-1], 1),
       "over_16": sum(t > 16 for t in times), "load": round(load, 1), "glide": "--glide" in sys.argv, "cpu_ms_a_key": round(spent * 10, 1)}
out["rss_mb"] = round(int(ps("rss") or 0) / 1024, 1)
foot = subprocess.run(["footprint", "-p", str(pid)], capture_output=True, text=True).stdout
m = re.search(r"Footprint:\s*([\d.]+) (\w+)", foot)
out["footprint"] = m.group(1) + " " + m.group(2) if m else "not known"
if rest:
    a = cpu(); end = time.perf_counter() + rest
    while time.perf_counter() < end:
        try: read(0.5)
        except EOFError: break
    out["cpu_seconds_at_rest"] = round(cpu() - a, 2); out["rest_seconds"] = rest
try:
    os.write(fd, b"\x03" if which != "s1" else b"\x1b:q!\r")
    quiet(0.3, 2)
except OSError: pass
try: os.kill(pid, signal.SIGTERM)
except ProcessLookupError: pass
os.waitpid(pid, 0)
print(json.dumps(out))
