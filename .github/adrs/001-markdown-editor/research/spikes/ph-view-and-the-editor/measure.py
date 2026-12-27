# Run where the Mac allows it: it starts each program 7 times and leaves it again.
# Start time and memory of ph-view and of the editor trial, through a pty that answers as Ghostty does.
#   python3 measure.py PROGRAM QUITKEYS FILE [RUNS]
import fcntl, os, pty, select, struct, sys, termios, time, statistics
prog, quit, f, runs = sys.argv[1], sys.argv[2].encode().decode("unicode_escape").encode(), sys.argv[3], int((sys.argv + ["7"])[4])
starts, mems = [], []
for n in range(runs):
    t0 = time.time()
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(prog, [prog, f])
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 120, 1920, 50 * 33))
    seen, last, pic = b"", None, False
    end = time.time() + 10
    while time.time() < end:
        if select.select([fd], [], [], 0.15)[0]:
            try: d = os.read(fd, 1 << 20)
            except OSError: break
            if not d: break
            seen += d
            if b"\x1b[16t" in d:
                os.write(fd, b"\x1b[6;33;16t\x1b_Gi=1;OK\x1b\\\x1b[?62c")
            if b"\x1b_G" in seen[20:]: pic = True
            last = time.time()
        elif pic:
            break
    starts.append((last - t0) * 1000)
    time.sleep(0.3)
    os.write(fd, quit)
    t = time.time() + 3
    while time.time() < t:
        if select.select([fd], [], [], 0.05)[0]:
            try:
                if not os.read(fd, 1 << 20): break
            except OSError: break
    _, st, ru = os.wait4(pid, 0)
    mems.append(ru.ru_maxrss / 1e6)
    os.close(fd)
    bytes_out = len(seen)
print(f"{os.path.basename(prog)} {os.path.basename(f)}: first page after {statistics.median(starts):.0f} ms (median of {runs}, {min(starts):.0f} to {max(starts):.0f}), most memory {statistics.median(mems):.1f} MB ({min(mems):.1f} to {max(mems):.1f}), exit {st}, {bytes_out} bytes drawn")
