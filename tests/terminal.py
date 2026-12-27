# What only a terminal has: the mouse, a paste, the line at the bottom, and saving. Through a real pty.
#   python3 tests/hands.py
import fcntl, os, pathlib, pty, re, select, shutil, struct, termios, time

here = pathlib.Path(__file__).resolve().parent.parent
bad = 0
notes, opened = here / "tmp/hands.notes.txt", here / "tmp/opened.txt"
said = lambda p=notes: p.read_text() if p.exists() else ""
# What a link opens outside is only written down.
(here / "tmp/open.sh").write_text(f"#!/bin/sh\necho \"$1\" >> '{opened}'\n")
(here / "tmp/open.sh").chmod(0o755)
os.environ["PH_VIEW_OPEN"] = str(here / "tmp/open.sh")
(here / "tmp/other.md").write_text("# Other\n\ntext\n\n## Part Two\n\n[home](hands.md)\n")


def session(name, text, steps):
    """Type each step, and give back the file and the last line at the bottom after each."""
    global bad
    f = here / "tmp/hands.md"
    f.unlink(missing_ok=True)
    notes.unlink(missing_ok=True)
    opened.unlink(missing_ok=True)
    if text is not None:
        f.write_text(text)
    pid, fd = pty.fork()
    if pid == 0:
        time.sleep(0.2)
        os.execv(here / "target/release/md-editor", ["md-editor", str(f)])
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
    try:
        os.write(fd, b"\x1b\x1b:q!\r")
    except OSError:
        pass  # it has quit already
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
session("the name of the marks is on the screen", "a\n", [("l", lambda t, b: "marks: one at a time" in b), ("\t", lambda t, b: "marks: whole paragraph" in b), ("\t", lambda t, b: "marks: only while typing" in b), ("\t", lambda t, b: "marks: one at a time" in b)])
session("a file that changed on the disk", "a\n", [("x", lambda t, b: "[+]" in b), (lambda f: f.write_text("other\n"), lambda t, b: True), (":w\r", lambda t, b: t == "other\n" and "changed on the disk" in b), (":w!\r", lambda t, b: t == "\n" and "written" in b)])
session("a new file", None, [("ihello\x1b", lambda t, b: t is None), (":w\r", lambda t, b: t == "hello\n")])
session(":q does not lose what is not written", "a\n", [("x:q\r", lambda t, b: "not written yet" in b)])
session("the wheel moves the view and not the cursor", "\n\n".join(f"line {i}" for i in range(80)) + "\n", [("10j", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M" * 20, lambda t, b: "11/159" not in b)])
drag = lambda a, b, y=60: f"\x1b[<0;{a};{y}M\x1b[<32;{(a + b) // 2};{y}M\x1b[<32;{b};{y}M\x1b[<0;{b};{y}m"
words = "one two three four\n\nfive **six** seven\n"

def notes_are(*lines):
    """The whole notes file, with only the name of the page in place of its path."""
    return lambda t, b: re.sub(r"(?m)^\S*hands\.md:", "p:", said()).splitlines() == list(lines)


session("the mouse selects, Enter comments", words, [(drag(104, 200) + "\r", lambda t, b: True), ("hey\r", lambda t, b: re.search(r"hands\.md:1: hey\n    > one t", said())), (":q\r", lambda t, b: t == words)])
session("v and Enter, also over marks, on two lines", words, [("wve\rshort\x1b\ror more\r", notes_are("p:1: short", "    or more", "    > two")), ("3GwvE\rbold\r", notes_are("p:1: short", "    or more", "    > two", "p:3: bold", "    > six"))])
session("only marks are selected: the paragraph has the comment", words, [("3Gwviw\rx\r", lambda t, b: t == words and "> five six seven" in said())])
session("V takes the whole line, and Escape keeps nothing", words, [("V\rno\x1b", lambda t, b: said() == "" and "not kept" in b), ("0V\r\r", notes_are("p:1: no", "    > one two three four"))])
session("a comment goes with its words, and :w writes the line", words, [("3Gwwviw\rx\r", notes_are("p:3: x", "    > six")), ("ggOnew\x1b:w\r", lambda t, b: ":4: x" in said())])
session("a comment is changed and removed", words, [("wviw\rfirst\r", notes_are("p:1: first", "    > two")), ("\r more\r", notes_are("p:1: first more", "    > two")), ("\r\x15\r", lambda t, b: not notes.exists())])
session("words that are gone and come back keep their comment", words, [("wviw\rx\r", lambda t, b: True), ("dd:w\r", notes_are("p:1: x", "    > two")), ("u:w\r", notes_are("p:1: x", "    > two")), ("\r y\r", notes_are("p:1: x y", "    > two"))])
session("next and back", words, [("viw\ra\r3Gviw\rb\r", lambda t, b: True), ("gg]c", lambda t, b: "3/3" in b), ("]c", lambda t, b: "1/3" in b), ("[c", lambda t, b: "3/3" in b)])
session("somebody else writes the comments", words, [(lambda f: notes.write_text("hands.md:3: from an agent\n    > six\nother.md:1: elsewhere\n    > text\n"), lambda t, b: True), ("j", lambda t, b: "1 comment" in b), ("ggviw\rmine\r", lambda t, b: "other.md:1: elsewhere\n    > text\n" in said() and "from an agent" in said() and "mine" in said())])
session("a link opens another page and Backspace comes back", "a [there](other.md#part-two) b\n", [("w\r", lambda t, b: "other.md" in b and "5/7" in b), ("\x7f", lambda t, b: "hands.md" in b and "1/1" in b), ("]lgx", lambda t, b: "other.md" in b)])
session("a click on a link", "[there](other.md) b\n", [("G$", lambda t, b: True), (click(110, 60), lambda t, b: "other.md" in b)])
session("links that lead outside, or nowhere", "[a](https://x.y/z) [b](no.md)\n", [("\r", lambda t, b: said(opened) == "https://x.y/z\n"), ("]l\r", lambda t, b: "there is no no.md" in b)])
session("a page that is not written stays", "[a](other.md) b\n", [("A!\x1b]l\r", lambda t, b: "hands.md" in b and "not written" in b)])
print("all good" if not bad else f"{bad} bad")
