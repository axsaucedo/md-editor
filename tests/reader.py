# What the programs that open a page need of it: ph, its panel beside the phantom, and the board.
import fcntl, os, pty, re, select, signal, struct, subprocess, termios, time
from pane import Pane, check, done, here, left, still_open

program, f, notes, sent = here / "target/release/phantom-markdown", here / "tmp/reader.md", here / "tmp/reader.notes.txt", here / "tmp/reader.sent.txt"
page = "# Title\n\none two\n\nthree [four](reader.md#title)\n\nfive\n\nsix\n"


def start(*args):
    f.write_text(page)
    for old in (notes, sent):
        old.unlink(missing_ok=True)
    return Pane("-M", *args, f)


# A key that ends it says which one, and the line. In a comment, in a selection and behind a search it is no such key.
ends = ("--ends", "y=yes,n=no,o=send")
p = start(*ends)
foot = p.foot()
check("the foot names them", "y yes" in foot and "n no" in foot, foot)
p.type("jj\rnoyn\r")
check("they are letters in a comment", "noyn" in notes.read_text(), notes.read_text())
p.type("vy")
p.type("/five\r")
check("n is the next match while one searches", "READING" in p.type("n"), p.foot())
p.type("\x0c")
p.type("n")
check("else it ends the page", p.seen.rstrip().endswith(b"n 7"), p.seen[-40:])
p.kill()

# At a line, as one left it.
p = start(*ends, "+5")
p.type("o")
check("opened at a line", p.seen.rstrip().endswith(b"o 5"), p.seen[-40:])
p.kill()

# Comments that are only shown.
f.write_text(page)
p = start("--sent", sent)
sent.write_text("reader.md:3: said before\n    > one two\n")
p.pump(1.2)
foot = p.type("j\r")
check("Enter does not change what was sent", "COMMENT" in foot, foot)
p.type("mine\r")
check("mine is another one", "mine" in notes.read_text() and "said before" not in notes.read_text() and "mine" not in sent.read_text(), notes.read_text())
p.close()

# The page changes while it is read: the line one is at stays on its words, also under a comment that is typed.
p = start()
p.type("jjj")
f.write_text("New first line.\n\n" + page)
p.pump(1.2)
check("the line stays on its words", "9/11" in p.type("\x0c"), p.foot())
p.type("\rhalf")
f.write_text("One more.\n\n" + f.read_text())
p.pump(1.2)
p.type(" done\r")
check("a comment that is typed goes with them", "reader.md:11: half done\n    > five" in notes.read_text(), notes.read_text())
p.type("/six\r")
f.write_text(f.read_text() + "\nsix again\n")
p.pump(1.2)
check("what was searched for is still that", "15/" in p.type("n\x0c") or "15/" in p.until(lambda foot: "15/" in foot), p.foot())
new = f.with_suffix(".new")
new.write_text(f.read_text() + "\nend\n")
new.replace(f)
p.pump(1.2)
check("also when the file is replaced", "/17" in p.type("\x0c") or "/17" in p.until(lambda foot: "/17" in foot), p.foot())
p.close()

# A file of comments that was named stays, also empty: the name is how ph keeps two pages of one document apart.
notes.write_text("")
p = Pane("-M", "--notes", notes, f)
for name, keys in (("left empty", "\rhalf\x15\x1b"), ("emptied", "\rx\rk\r\x15\r")):
    p.type(keys)
    check(f"the file stays when a comment is {name}", notes.exists() and notes.read_text() == "", notes.exists() and notes.read_text())
# What is selected has the colour that ph searches for, in the cells of its rows and of no others.
p.type("v")
check("ph finds what is selected", b"H\x1b[0m\x1b[1m" in p.seen, p.seen[-200:])
p.type("\x1b")
p.seen = b""
p.type("j")
check("and only that", b"H\x1b[0m\x1b[1m" not in p.seen and b"\x1b[48;" not in p.seen)
# Closed by a person it ends with 0, and from outside it does not.
p.type("q")
check("closed by a person", p.kill() == 0)
for sig in (signal.SIGTERM, signal.SIGHUP):
    p = Pane("-M", f)
    status = p.kill(sig)
    check(f"closed from outside by {sig.name}", status > 0, status)

# Its pictures are some MB for each page, and go with it however it ends. Nothing can be done against a SIGKILL.
folder = lambda p: left / f"phantom-markdown-{p.pid}"
for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT, signal.SIGQUIT):
    p = Pane("-M", f)
    had = folder(p).exists()
    p.kill(sig)
    check(f"no pictures stay after {sig.name}", had and not folder(p).exists(), had)
p = Pane("-M", f)
os.close(p.fd)
gone = os.waitstatus_to_exitcode(os.waitpid(p.pid, 0)[1])
still_open.discard(p.pid)
check("nor when the terminal is gone", not folder(p).exists(), gone)

# After a SIGKILL the next one that opens a page removes them, and only them. `left` is a temporary directory of our own.
p = Pane("-M", f)
p.kill(9)
killed, runs = folder(p), Pane("-M", f)
kept = [left / "phantom-markdown-999999", left / "phantom-markdown-other", left / "other-999998", left / "phantom-markdown-999997"]
for k in kept[:3]:
    k.mkdir()
    (k / "1.rgba").write_text("x")
(kept[0] / "words.md").write_text("not a picture")
kept[3].symlink_to(kept[2])
had = killed.exists()
p = Pane("-M", f)
for _ in range(50):
    if not killed.exists():
        break
    p.pump(0.1)
check("the next one sweeps", not killed.exists(), had)
p.pump(0.5)
check("and only what is of nobody", all(k.exists() for k in [*kept, folder(p), folder(runs), kept[2] / "1.rgba"]), list(left.iterdir()))
p.close()
runs.close()

# No comment gets lost, however the page is closed: finished, or cut off while it is typed. Only Escape twice deletes one.
said = lambda: notes.read_text() if notes.exists() else ""
for name, keys, end, holds in (
    ("asked, and the pane closed", "jj\rmy words\x1b", signal.SIGHUP, ":5: (unfinished) my words\n"),
    ("q as a letter, and the pane closed", "jj\rmy words q", signal.SIGHUP, ":5: (unfinished) my words q\n"),
    ("ended", "jj\rmy words", signal.SIGTERM, ":5: (unfinished) my words\n"),
    ("killed", "jj\rmy words", signal.SIGKILL, ":5: (unfinished) my words\n"),
    ("changed, asked and closed", "jj\rmy\rk\r words\x1b", signal.SIGHUP, ":5: (unfinished) my words\n"),
    ("emptied and left with Escape", "jj\rmy words\rk\r\x15\x1b", "q", ":5: my words\n"),
    ("a change cut off", "jj\rmy words\rk\r, more", signal.SIGHUP, ":5: (unfinished) my words, more\n"),
):
    p = start()
    for k in re.findall(r"\x1b|[^\x1b]+", keys):
        p.type(k)
    if isinstance(end, str):
        p.type(end)
        p.kill()
    else:
        p.kill(end)
    check(f"a comment stays: {name}", holds in said(), said())
    if "unfinished" in holds and "change" not in name:
        p = Pane("-M", f)
        p.type("jjj\r!\r")
        check(f"and goes on where it was: {name}", holds.replace("(unfinished) ", "").rstrip() + "!" in said() and "unfinished" not in said(), said())
        p.close()

# The same with a page that a link led to.
other = here / "tmp/reader2.md"
other.write_text("# Other\n\nwords\n")
f.write_text("[there](reader2.md)\n")
p = Pane("-M", f)
p.type("\x1b[B\r")
other.write_text("# Other\n\nmore\n\nwords\n")
p.pump(1.2)
check("a page behind a link is followed", "/5" in p.type("\x0c") and "reader2.md" in p.foot(), p.foot())

# Another size of the letters, with as many rows and columns: all is drawn again.
p.cell, p.seen = (20, 10), b""
fcntl.ioctl(p.fd, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 100, 1000, 24 * 20))
os.kill(p.pid, signal.SIGWINCH)
p.pump(1)
check("pictures follow the size of the letters", b"\x1b_G" in p.seen and b"a=T" in p.seen, p.seen[-200:])
p.close()

# Tab runs another program in its place, and the page is back behind it.
p = start("--tab", "echo it runs; sleep 0.3")
p.type("j\t", 0.5)
# On a busy Mac a program can take 10 s to start, and the page is back only behind it.
for _ in range(40):
    p.pump(0.5)
    if b"it runs" in p.seen and "3/9" in p.type("\x0c"):
        break
check("Tab runs a program", b"it runs" in p.seen and "3/9" in p.foot(), p.foot())
p.close()

# Copied: a line that was broken to fit is one, and an empty line between two stays.
from pane import clip
long = " ".join(["word"] * 60)
f.write_text(long + "\n\nnext\n")
p = Pane("-M", f)
p.type("VGy")
check("copied with its lines", clip.read_text() == long + "\n\nnext", clip.read_text())
p.type("\x1b[<0;150;60M\x1b[<32;1500;60M\x1b[<32;1500;110M\x1b[<0;1500;110m")
now = clip.read_text()
check("a drag copies what one reads", "\n" not in now and now == now.strip() and set(now.split()[1:-1]) == {"word"} and len(now) > 100, now)
p.close()


# Printed: into a pipe as it is, and into a terminal as pictures, or in colour where none show.
def printed(shows, *args):
    pid, fd = pty.fork()
    if pid == 0:
        os.execv(program, ["phantom-markdown", "--print", *map(str, args)])
    seen, end = b"", time.time() + 5
    while time.time() < end:
        if select.select([fd], [], [], 0.05)[0]:
            try:
                d = os.read(fd, 1 << 16)
            except OSError:
                break
            if not d:
                break
            seen += d
            if b"\x1b[16t" in d:
                os.write(fd, b"\x1b[6;33;16t" + (b"\x1b_Gi=1;OK\x1b\\" if shows else b"") + b"\x1b[?62c")
    os.waitpid(pid, 0)
    return seen


f.write_text(page)
check("into a pipe", subprocess.run([program, "--print", f], capture_output=True, text=True).stdout == page)
check("from a pipe", subprocess.run([program, "--print"], input=page, capture_output=True, text=True).stdout == page)
seen = printed(True, f)
check("as pictures", b"f=100" in seen and b"\x1b_ph;" in seen and b"one two" not in seen, seen[:200])
seen = printed(False, f)
check("in colour", b"one two" in seen and b"f=100" not in seen and b"\x1b[1m" in seen, seen[:200])
f.write_text("a\x1b]0;made up\x07b\n")
seen = printed(False, f)
check("in colour without control characters", b"a]0;made upb" in seen and b"\x1b]0;" not in seen, seen[:200])
done("reader")
