# What only a terminal has: the mouse, a paste, the line at the bottom, and saving. Through a real pty.
#   python3 hands.py
import fcntl, os, pathlib, pty, re, select, shutil, struct, termios, time

here = pathlib.Path(__file__).resolve().parent
bad = 0


def session(name, text, steps):
    """Type each step, and give back the file and the last line at the bottom after each."""
    global bad
    f = here / "tmp/hands.md"
    f.unlink(missing_ok=True)
    if text is not None:
        f.write_text(text)
    pid, fd = pty.fork()
    if pid == 0:
        time.sleep(0.2)
        os.execv(here / "target/release/one-page", ["one-page", str(f)])
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 1600, 24 * 33))
    seen = b""

    def pump(quiet):
        nonlocal seen
        end = time.time() + quiet
        while time.time() < end:
            if select.select([fd], [], [], 0.02)[0]:
                try:
                    d = os.read(fd, 1 << 16)
                except OSError:
                    return
                if not d:
                    return
                seen += d
                if b"\x1b[16t" in d:
                    os.write(fd, b"\x1b[6;33;16t\x1b_Gi=1;OK\x1b\\\x1b[?62c")

    pump(1.2)
    for keys, look in steps:
        if callable(keys):
            keys(f)
        else:
            os.write(fd, keys.encode())
        pump(0.5)
        foot = re.sub(rb"\x1b\[[^A-Za-z]*[A-Za-z]", b"", seen[seen.rfind(b"\x1b[24;1H"):].split(b"\x1b[?2026l")[0]).decode("utf-8", "replace")
        got = look(f.read_text() if f.exists() else None, foot)
        if not got:
            bad += 1
            print(f"{name}: not after {keys!r}: {foot!r} {f.read_text() if f.exists() else None!r}")
    os.write(fd, b"\x1b\x1b:q!\r")
    pump(0.4)
    try:
        os.kill(pid, 9)
    except ProcessLookupError:
        pass
    os.waitpid(pid, 0)


click = lambda x, y: f"\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m"
session("a click ticks a task", "- [ ] a\n- [x] b\n", [(click(127, 60) + ":w\r", lambda t, b: t == "- [x] a\n- [x] b\n"), (click(127, 115) + ":w\r", lambda t, b: t == "- [x] a\n- [ ] b\n")])
session("a paste is put in as it is", "x\n", [("A\x1b[200~- a\n  - b\n\tc\x1b[201~\x1b:w\r", lambda t, b: t == "x- a\n  - b\n    c\n"), ("u:w\r", lambda t, b: t == "x\n")])
session("a paste outside of insert mode", "x\n", [("\x1b[200~ab\x1b[201~:w\r", lambda t, b: t == "xab\n")])
session("the name of the marks is on the screen", "a\n", [("l", lambda t, b: "marks: one at a time" in b), ("\t", lambda t, b: "marks: whole paragraph" in b), ("\t", lambda t, b: "marks: one at a time" in b)])
session("a file that changed on the disk", "a\n", [("x", lambda t, b: "[+]" in b), (lambda f: f.write_text("other\n"), lambda t, b: True), (":w\r", lambda t, b: t == "other\n" and "changed on the disk" in b), (":w!\r", lambda t, b: t == "\n" and "written" in b)])
session("a new file", None, [("ihello\x1b", lambda t, b: t is None), (":w\r", lambda t, b: t == "hello\n")])
session(":q does not lose what is not written", "a\n", [("x:q\r", lambda t, b: "not written yet" in b)])
session("the wheel moves the view and not the cursor", "\n\n".join(f"line {i}" for i in range(80)) + "\n", [("10j", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M" * 20, lambda t, b: "11/159" not in b)])
print("all good" if not bad else f"{bad} bad")
