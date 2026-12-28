# The program in a terminal of its own, for the tests: type into it, read its last line, end it.
import base64, fcntl, os, pathlib, pty, re, select, shutil, struct, termios, time

here = pathlib.Path(__file__).resolve().parent.parent
program = os.environ.get("MD_EDITOR", here / "target/release/md-editor")  # another build, to see a test fail there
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
for name, does in (("pbcopy", "exit 1"), ("pbpaste", f"cat '{clip}'")):
    (here / "tmp/bin" / name).write_text(f"#!/bin/sh\n{does}\n")
    (here / "tmp/bin" / name).chmod(0o755)
os.environ["PATH"] = f"{here / 'tmp/bin'}:{os.environ['PATH']}"


class Pane:
    def __init__(self, *args, early="", rows=24, cols=100):
        self.seen, self.pid, self.cell = b"", None, (33, 16)
        self.told, self.rows = 0, rows
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            time.sleep(0.2)
            os.execv(program, ["md-editor", *map(str, args)])
        os.write(self.fd, early.encode())
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, cols * 16, rows * 33))
        # The first start of a new build can take the Mac some seconds.
        end = time.time() + 15
        while b"\x1b[?2026l" not in self.seen and time.time() < end:
            self.pump(0.2)
        self.pump(0.6)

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
                # The terminal has the clipboard. What it gets may come in pieces.
                for words in re.findall(rb"\x1b]52;c;([^\x1b]*)\x1b", self.seen[self.told:]):
                    clip.write_bytes(base64.b64decode(words))
                    self.told = self.seen.rfind(b"\x1b]52;c;") + 1
                if b"\x1b[16t" in d:
                    os.write(self.fd, b"\x1b[6;%d;%dt\x1b_Gi=1;OK\x1b\\\x1b[?62c" % self.cell)

    def type(self, keys, quiet=0.5):
        os.write(self.fd, keys.encode())
        self.pump(quiet)
        return self.foot()

    def foot(self):
        last = self.seen[self.seen.rfind(b"\x1b[%d;1H" % self.rows):].split(b"\x1b[?2026l")[0]
        return re.sub(rb"\x1b\[[^A-Za-z]*[A-Za-z]", b"", last).decode("utf-8", "replace")

    def until(self, look, most=15):
        # As soon as it is so, and at the latest after that many seconds: a busy Mac is slow.
        end = time.time() + most
        while not look(self.foot()) and time.time() < end:
            self.pump(0.1)
        return self.foot()

    def ended(self):
        # Looked at and not collected, so that kill() still can.
        for _ in range(30):
            if os.waitid(os.P_PID, self.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT):
                return True
            time.sleep(0.1)
        return False

    def kill(self, sig=9):
        try:
            os.kill(self.pid, sig)
        except ProcessLookupError:
            pass
        if sig != 9:
            self.pump(0.4)
        os.close(self.fd)
        return os.waitstatus_to_exitcode(os.waitpid(self.pid, 0)[1])

    def close(self):
        try:
            self.type("\x1b\x1b:q!\r", 0.4)
        except OSError:
            pass  # it has quit already
        self.kill()
