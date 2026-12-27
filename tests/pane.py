# The program in a terminal of its own, for the tests: type into it, read its last line, end it.
import fcntl, os, pathlib, pty, re, select, shutil, struct, termios, time

here = pathlib.Path(__file__).resolve().parent.parent
opened, state = here / "tmp/opened.txt", here / "tmp/state"
shutil.rmtree(state, ignore_errors=True)  # what a run before this one left
# What a link opens outside is only written down, and words that are not saved are kept in our own folder.
(here / "tmp/open.sh").write_text(f"#!/bin/sh\necho \"$1\" >> '{opened}'\n")
(here / "tmp/open.sh").chmod(0o755)
os.environ["PH_VIEW_OPEN"] = str(here / "tmp/open.sh")
os.environ["XDG_STATE_HOME"] = str(state)
# Not the real clipboard either.
clip = here / "tmp/clip.txt"
(here / "tmp/bin").mkdir(exist_ok=True)
for name, does in (("pbcopy", f"cat > '{clip}'"), ("pbpaste", f"cat '{clip}'")):
    (here / "tmp/bin" / name).write_text(f"#!/bin/sh\n{does}\n")
    (here / "tmp/bin" / name).chmod(0o755)
os.environ["PATH"] = f"{here / 'tmp/bin'}:{os.environ['PATH']}"


class Pane:
    def __init__(self, *args):
        self.seen, self.pid, self.cell = b"", None, (33, 16)
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            time.sleep(0.2)
            os.execv(here / "target/release/md-editor", ["md-editor", *map(str, args)])
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 1600, 24 * 33))
        self.pump(1.2)

    def pump(self, quiet):
        end = time.time() + quiet
        while time.time() < end:
            if select.select([self.fd], [], [], 0.02)[0]:
                try:
                    d = os.read(self.fd, 1 << 16)
                except OSError:
                    return
                if not d:
                    return
                self.seen += d
                if b"\x1b[16t" in d:
                    os.write(self.fd, b"\x1b[6;%d;%dt\x1b_Gi=1;OK\x1b\\\x1b[?62c" % self.cell)

    def type(self, keys, quiet=0.5):
        os.write(self.fd, keys.encode())
        self.pump(quiet)
        return self.foot()

    def foot(self):
        last = self.seen[self.seen.rfind(b"\x1b[24;1H"):].split(b"\x1b[?2026l")[0]
        return re.sub(rb"\x1b\[[^A-Za-z]*[A-Za-z]", b"", last).decode("utf-8", "replace")

    def kill(self, sig=9):
        try:
            os.kill(self.pid, sig)
        except ProcessLookupError:
            pass
        if sig != 9:
            self.pump(0.4)
        os.close(self.fd)
        os.waitpid(self.pid, 0)

    def close(self):
        try:
            self.type("\x1b\x1b:q!\r", 0.4)
        except OSError:
            pass  # it has quit already
        self.kill()
