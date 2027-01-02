# The program in a terminal of its own, for the tests: type into it, read its last line, end it.
import atexit, base64, fcntl, os, pathlib, pty, re, select, shutil, signal, struct, subprocess, sys, termios, threading, time

here = pathlib.Path(__file__).resolve().parent.parent
program = os.environ.get("PHANTOM_MARKDOWN", here / "target/release/phantom-markdown")  # another build, to see a test fail there
# A folder for each script, since they run beside each other. What a run before this one left goes.
own = here / "tmp/pane" / pathlib.Path(sys.argv[0]).stem
shutil.rmtree(own, ignore_errors=True)
(own / "bin").mkdir(parents=True)
opened, where, state = own / "opened.txt", own / "where.txt", own / "state"
# What a link opens outside is only written down, with the folder that it is opened from, and words that are not saved are kept in our own folder.
(own / "open.sh").write_text(f"#!/bin/sh\npwd > '{where}'\necho \"$1\" >> '{opened}'\n")
(own / "open.sh").chmod(0o755)
# The pictures of the pages lie here and not among those of the real ones.
left = own / "T"
left.mkdir()
atexit.register(shutil.rmtree, left, True)
os.environ["TMPDIR"] = str(left)
os.environ["PH_VIEW_OPEN"] = str(own / "open.sh")
os.environ["XDG_STATE_HOME"] = str(state)
# Not the real clipboard either.
clip = own / "clip.txt"
for name, does in (("pbcopy", "exit 1"), ("pbpaste", f"cat '{clip}'")):
    (own / "bin" / name).write_text(f"#!/bin/sh\n{does}\n")
    (own / "bin" / name).chmod(0o755)
os.environ["PATH"] = f"{own / 'bin'}:{os.environ['PATH']}"


host = {}


def ran(*args):
    """The program with these words and --keys, without a terminal: how it ended and what it said. With MANY one program takes
    them all, which saves the start of each. That is for make quick; make test starts it each time, as a person does."""
    args = [str(a) for a in args]
    if not os.environ.get("MANY") or "--theme" in args:
        return subprocess.run([program, *args], capture_output=True, text=True, timeout=120)
    # One for each process and thread, since some scripts have several beside each other.
    who = os.getpid(), threading.get_ident()
    if who not in host:
        host[who] = subprocess.Popen([program, "--many"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    it, words = host[who], [a.encode() for a in args]
    it.stdin.write(b"%d\n" % len(words) + b"".join(b"%d\n%s" % (len(w), w) for w in words))
    it.stdin.flush()
    end, long = map(int, it.stdout.readline().split())
    return subprocess.CompletedProcess(args, end, it.stdout.read(long).decode(), "")


wrong = []


def check(what, good, *saw):
    if not good:
        wrong.append(what)
        print(f"{what}:", *map(repr, saw))


def done(name):
    print(f"{name}: {len(wrong)} bad" if wrong else f"{name}: all good")
    raise SystemExit(bool(wrong))


still_open = set()


# A script that hangs ends here, and its editors with it, since their terminal is gone.
signal.alarm(600)


@atexit.register
def close_all():
    # A script that breaks off leaves no editor behind.
    for pid in still_open:
        try:
            os.kill(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass


class Pane:
    def __init__(self, *args, early="", rows=24, cols=100):
        self.seen, self.pid, self.cell = b"", None, (33, 16)
        self.told, self.rows = 0, rows
        self.pid, self.fd = pty.fork()
        if self.pid:
            still_open.add(self.pid)
        if self.pid == 0:
            time.sleep(0.2)
            os.execv(program, ["phantom-markdown", *map(str, args)])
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
        # A terminal reads while it writes. Without that, many keys at once fill the line, and both sides wait for each other.
        keys = keys.encode()
        os.set_blocking(self.fd, False)
        while keys:
            try:
                keys = keys[os.write(self.fd, keys):]
            except BlockingIOError:
                self.pump(0.02)
        os.set_blocking(self.fd, True)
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
        for _ in range(150):
            if os.waitid(os.P_PID, self.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT):
                return True
            time.sleep(0.1)
        return False

    def kill(self, sig=signal.SIGTERM):
        # As a pane that is closed ends it. After a SIGKILL its pictures stay, so that is only for the tests that are about it.
        try:
            os.kill(self.pid, sig)
        except ProcessLookupError:
            pass
        # It ends once somebody has read its last words.
        end = time.time() + 15
        while time.time() < end:
            pid, status = os.waitpid(self.pid, os.WNOHANG)
            if pid:
                break
            self.pump(0.02)
        else:
            os.kill(self.pid, 9)
            os.close(self.fd)
            raise RuntimeError(f"it did not end after signal {sig}")
        os.close(self.fd)
        still_open.discard(self.pid)
        return os.waitstatus_to_exitcode(status)

    def close(self):
        try:
            self.type("\x1b\x1b:q!\r", 0.4)
        except OSError:
            pass  # it has quit already
        self.kill()
