# Nothing is lost and nothing is changed that nobody changed. The program is killed while one types and while it
# saves, others write the same file, and files that are odd stay as they are.
#   python3 tests/safety.py [HOW MANY KILLS]
import os, random, re, shutil, subprocess, sys
from pane import Pane, check, done, here, program, state

kills = int(sys.argv[1]) if len(sys.argv) > 1 else 15
box = here / "tmp/safety"
shutil.rmtree(box, ignore_errors=True)
shutil.rmtree(state, ignore_errors=True)
box.mkdir(parents=True)
f = box / "page.md"


def kept():
    d = state / "phantom-markdown"
    return sorted(p.name.split(".")[-1] for p in d.iterdir()) if d.exists() else []


# Killed after typing: it is all there again.
f.write_text("one\n\ntwo\n")
p = Pane(f)
p.type("Ohello there\x1b")
p.kill(9)
check("the file was not touched", f.read_text() == "one\n\ntwo\n")
check("what is kept is for its owner only", (state / "phantom-markdown").stat().st_mode & 0o777 == 0o700, oct((state / "phantom-markdown").stat().st_mode))
p = Pane(f)
check("it asks", "never saved" in p.foot(), p.foot())
p.type("x")
check("only y and n answer", "never saved" in p.foot(), p.foot())
check("taken, not saved", "[+]" in p.type("y") or "not saved yet" in p.foot(), p.foot())
p.type(":w\r")
check("saved", f.read_text() == "hello there\none\n\ntwo\n", f.read_text())
p.close()
check("nothing is left behind", kept() == [], kept())

# Words that the program kept when it was called md-editor are asked about too, and go from there once they are saved.
f.write_text("one\n")
p = Pane(f)
p.type("Ofrom before\x1b")
p.kill(9)
(state / "phantom-markdown").rename(state / "md-editor")
p = Pane(f)
check("it asks for words kept under the old name", "never saved" in p.foot(), p.foot())
p.type("y")
p.type(":w\r")
check("they are in the page", f.read_text() == "from before\none\n", f.read_text())
p.close()
check("and nowhere else", kept() == [] and not list((state / "md-editor").iterdir()), kept(), list((state / "md-editor").iterdir()))
f.write_text("hello there\none\n\ntwo\n")

# The pane is closed, which sends a hangup. This time the words are not wanted.
p = Pane(f)
p.type("ddihalf")
p.kill(1)
p = Pane(f)
check("it asks after a hangup", "never saved" in p.foot(), p.foot())
check("n says where they are", "kept in ~/" in p.type("n"), p.foot())
p.close()
check("they are kept, and only they", kept() == ["left"], kept())
p = Pane(f)
check("it does not ask twice", "never saved" not in p.foot(), p.foot())
p.close()

# Taken with y, but the new copy cannot be written: then the old one stays, since it is the only one.
shutil.rmtree(state)
p = Pane(f)
p.type("Oonly here\x1b")
p.kill(9)
p = Pane(f)
check("it asks for them", "never saved" in p.foot(), p.foot())
(state / f"phantom-markdown/{next((state / 'phantom-markdown').glob(f'{p.pid}-*.lock')).stem}.new").mkdir()
p.type("y")
p.kill(9)
p = Pane(f)
check("words that could not be kept anew are still there", "never saved" in p.foot(), p.foot())
p.type("n")
p.close()

# Two at once on one page, and both are killed: the newest words are asked about first, and then the others.
shutil.rmtree(state)
f.write_text("one\n")
p, q = Pane(f), Pane(f)
p.type("Ofirst\x1b")
q.type("Osecond\x1b")
p.kill(9)
q.kill(9)
p = Pane(f)
p.type("y")
p.type(":w\r")
check("of two that were left the newest comes first", f.read_text() == "second\none\n", f.read_text())
p.close()
p = Pane(f)
check("and then the other", "never saved" in p.foot(), p.foot())
p.type("y")
p.type(":w!\r")
check("with its own words", f.read_text() == "first\none\n", f.read_text())
p.close()

# A link that leads to no text: one stays on the page, and what is typed after that is kept as before.
shutil.rmtree(state)
f.write_text("[a](bad.md)\n\ntwo\n")
(box / "bad.md").write_bytes(b"caf\xe9\n")
p = Pane("-R", f)
check("a link to no text is not opened", "not text" in p.type("\t\r"), p.foot())
p.type("Gx")
p.kill(9)
p = Pane(f)
check("words typed after a link that did not open are kept", "never saved" in p.foot(), p.foot())
p.type("n")
p.close()

# The page is opened by another name the next time.
shutil.rmtree(state)
other = box / "other name.md"
other.symlink_to("page.md")
p = Pane(other)
p.type("Oby a link\x1b")
p.kill(9)
p = Pane(f)
check("it asks by the other name too", "never saved" in p.foot(), p.foot())
p.type("n")
p.close()
other.unlink()

# :q! means it.
shutil.rmtree(state)
p = Pane(f)
p.type("x:q!\r")
p.close()
check(":q! leaves nothing", kept() == [], kept())

# Two at once: the second does not take the words of the first.
p = Pane(f)
p.type("x")
q = Pane(f)
check("one that still runs is left alone", "never saved" not in q.foot(), q.foot())
q.close()
p.close()

# Killed at any moment while it types and saves: the file is one of those that were saved, whole.
long = "".join(f"line {i} of a long page, with **bold** words\n\n" for i in range(1500))
r = random.Random(1)
for n in range(kills):
    f.write_text(long)
    shutil.rmtree(state, ignore_errors=True)
    p = Pane(f)
    os.write(p.fd, b"".join(b"Oa%d\x1b:w\r" % i for i in range(20)))
    p.pump(r.random() * 0.5)
    p.kill(9)
    now, whole = f.read_text(), [long]
    for i in range(20):
        whole.append(f"a{i}\n" + whole[-1])
    check("a whole file after a kill", now in whole, len(now))
print(f"killed {kills} times while saving, the last had {whole.index(now) if now in whole else '?'} saves behind it, {len(list(box.glob('.*.new')))} left a file beside")

Pane(f).close()
check("the next one sweeps up", not list(box.glob(".*.new")))
runs = box / f".page.md.{os.getpid()}.new"
runs.write_text("half")
Pane(f).close()
check("but not what a program that still runs is writing", runs.exists())
runs.unlink(missing_ok=True)

# Somebody else writes the page.
shutil.rmtree(state, ignore_errors=True)
f.write_text("one two\n\nthree\n")
p = Pane(f)
p.type("G")
# In one step, as programs save. Written in place the file is empty for a moment, and if the editor reads it then, the x below
# falls on an empty page.
def others(text):
    new = f.with_suffix(".others")
    new.write_text(text)
    new.replace(f)


others("new\n\none two\n\nthree\n")
check("it is taken when nothing is open", "somebody else" in p.until(lambda foot: "somebody else" in foot), p.foot())
p.type("ggx")
others("theirs\n")
check("it says so when something is", "somebody else" in p.until(lambda foot: "somebody else" in foot), p.foot())
p.type(":w\r")
check(":w does not write over it", f.read_text() == "theirs\n")
for keys in (":wq\r", "ZZ"):
    p.type(keys)
    check(f"{keys!r} does not close then, and writes nothing", not os.waitid(os.P_PID, p.pid, os.WEXITED | os.WNOHANG | os.WNOWAIT) and f.read_text() == "theirs\n", p.foot())
p.type(":e\r")
check(":e does not drop words", "not written" in p.foot(), p.foot())
p.type(":e!\rAx\x1b:w\r")
check(":e! takes theirs", f.read_text() == "theirsx\n", f.read_text())
p.close()

# Written in place, and as long as before: only the time tells.
f.write_text("one\n")
p = Pane(f)
p.type("x")
f.write_text("two\n")
p.type(":w\r")
check(":w does not write over a page of the same length", f.read_text() == "two\n", f.read_text())
p.close()
# Gone: the words are all that is left of it, so :w makes it again. And :w with a name is not :w.
f.write_text("one\n")
p = Pane(f)
p.type("x:w other.md\r")
check(":w with a name behind it is refused, and saves nothing", "no such command" in p.foot() and f.read_text() == "one\n", p.foot(), f.read_text())
f.unlink()
p.type(":w\r")
check("a page that somebody has deleted is made again", f.exists() and f.read_text() == "ne\n", p.foot())
p.close()

# An agent answers a comment and writes a new one, while the words of the first are changed and all moves down a line. :w comes
# before the editor has had a moment to look. The last two say the same of the same words in two places.
notes = box / "page.notes.txt"
twins = "page.md:5: twin\n    > same\npage.md:7: twin\n    > same\n"
f.write_text("one\n\ntwo old words\n\nsame\n\nsame\n")
notes.write_text("page.md:3: mine\n    > two old words\n" + twins)
p = Pane(f)
notes.write_text("page.md:3: mine\n    an answer\n    > two old words\n" + twins + "page.md:1: theirs\n    > one\n")
p.type("3Gwcwnew\x1bggOnew line\x1b:w\r")
said = re.sub(r"(?m)^\S*page\.md:", "page.md:", notes.read_text())
check("the page is as it was typed", f.read_text() == "new line\none\n\ntwo new words\n\nsame\n\nsame\n", f.read_text())
for name, one in (("a new comment of an agent", "page.md:2: theirs\n    > one\n"), ("an answer, at the changed words", "page.md:4: mine\n    an answer\n    > two new words\n"),
                  ("two of the same", "page.md:6: twin\n    > same\npage.md:8: twin\n    > same\n")):
    check(f":w keeps {name}", said.count(one) == 1, said)
check("and no more than these", said.count("page.md:") == 4, said)
p.close()
notes.unlink()

# Somebody else writes the page, and it is no text any more: nothing of ours goes over what could not be read.
f.write_text("one two\n")
p = Pane(f)
theirs = b"caf\xe9 of somebody else\n"
new = f.with_suffix(".others")
new.write_bytes(theirs)
new.replace(f)
check("it says that the page is no text now", "not text" in p.until(lambda foot: "not text" in foot), p.foot())
was = len(p.seen)
p.pump(2)
check("and draws nothing anew for it", len(p.seen) == was, p.seen[was:][:200])
p.type("x:w\r")
check(":w does not write over it", f.read_bytes() == theirs, f.read_bytes())
p.type(":e!\r")
check(":e! says it too", "not text" in p.foot(), p.foot())
p.type("x:w\r")
check("nor does :w after :e!", f.read_bytes() == theirs, f.read_bytes())
p.type(":w!\r")
check(":w! does", f.read_bytes() not in (theirs, b"one two\n") and f.read_bytes().endswith(b"two\n"), f.read_bytes())
p.close()

# Odd files: one word is changed, and all else stays.
def odd(name, before, after, keys="cwnew\x1b:w\r"):
    f.write_bytes(before)
    p = Pane(f)
    p.type(keys)
    p.close()
    check(name, f.read_bytes() == after, f.read_bytes())

odd("a byte order mark", b"\xef\xbb\xbfone two\n", b"\xef\xbb\xbfnew two\n")
odd("lines of Windows", b"one two\r\n\r\nb\r\n", b"new two\r\n\r\nb\r\n")
odd("both kinds of lines", b"one two\r\n\r\nb\n", b"new two\r\n\r\nb\n")
odd("no last line break", b"one two\n\nb", b"new two\n\nb")
odd("tabs and blanks at the ends", b"one two  \n\n\tb\t \n", b"new two  \n\n\tb\t \n")
odd("an empty file", b"", b"a\n", "ia\x1b:w\r")
f.write_bytes(b"\xff\xfe\x00")
p = subprocess.run([here / "target/release/phantom-markdown", f], capture_output=True, text=True)
check("not text", p.returncode == 1 and "not text" in p.stderr and f.read_bytes() == b"\xff\xfe\x00", p.stderr)

# What the file is: its rights, its tags, a link to it, two names, one that may not be written, a folder that may not.
def save(at):
    p = Pane(at)
    foot = p.type("cwnew\x1b:w\r")
    p.close()
    return foot

f.write_text("one\n")
f.chmod(0o640)
subprocess.run(["xattr", "-w", "com.example.tag", "red", f], check=True)
save(f)
check("rights", f.stat().st_mode & 0o777 == 0o640, oct(f.stat().st_mode))
check("tags", subprocess.run(["xattr", "-p", "com.example.tag", f], capture_output=True, text=True).stdout == "red\n")
link = box / "link.md"
link.symlink_to("page.md")
f.write_text("one\n")
save(link)
check("a link stays a link", link.is_symlink() and f.read_text() == "new\n")
os.link(f, box / "second.md")
f.write_text("one\n")
save(f)
check("two names stay one file", (box / "second.md").read_text() == "new\n" and f.stat().st_nlink == 2)
(box / "second.md").unlink()
f.write_text("one\n")
f.chmod(0o444)
check("one that may not be written", "not written" in save(f) and f.read_text() == "one\n", f.read_text())
f.chmod(0o644)
inner = box / "closed"
inner.mkdir()
(inner / "a.md").write_text("one\n")
inner.chmod(0o555)
save(inner / "a.md")
inner.chmod(0o755)
check("a folder that may not be written", (inner / "a.md").read_text() == "new\n", (inner / "a.md").read_text())

# A notes file beside the page that is a link, is no text or never ends: it stays as it is, and the comment stays in its box.
f.write_text("one\n")
aside, odd_bytes = box / "page.notes.txt", b"\xff\xfe no text\n"
for name, at in (("a link", box / "else.txt"), ("no text", aside)):
    at.write_bytes(odd_bytes)
    if at != aside:
        aside.symlink_to(at)
    p = Pane(f)
    p.type("\r")
    p.type("hey")
    foot = p.type("\r")
    check(f"notes that are {name} are not written over", at.read_bytes() == odd_bytes, at.read_bytes())
    check(f"and it says so: {name}", "cannot keep" in foot, foot)
    p.close()
    check(f"nor when the page is closed: {name}", at.read_bytes() == odd_bytes, at.read_bytes())
    aside.unlink()
os.mkfifo(aside)
try:
    subprocess.run([program, "-R", f, "--keys", "j"], capture_output=True, timeout=20)
except subprocess.TimeoutExpired:
    check("notes that never end are not read", False)
aside.unlink()

p = Pane("+3", f)
f.write_text("a\n\nb\n\nc\n")
p.close()
# What a page leads to and never ends is not read.
for name, page in (("a page that is a device", box / "device.md"), ("a picture that never ends", box / "picture.md")):
    if "picture" in name:
        os.mkfifo(box / "pipe.png")
        page.write_text("one\n\n![a](pipe.png)\n")
    else:
        page.symlink_to("/dev/null")
    try:
        ran = subprocess.run([program, "-R", page, "--keys", "j"], capture_output=True, text=True, timeout=20)
        check(f"{name} is not read", "picture" in name or ran.returncode and "device" in ran.stderr, ran)
    except subprocess.TimeoutExpired:
        check(f"{name} is not read", False)
p = Pane("+3", f)
check("begins at a line", "3/5" in p.foot(), p.foot())
p.close()
said = subprocess.run([program, "--version"], capture_output=True, text=True).stdout
check("it says its version", re.fullmatch(r"phantom-markdown \d+\.\d+\.\d+\n", said), said)
for word, says in (("--help", "phantom-markdown [-R | -M] [+LINE] FILE"), ("--pritn", "--pritn is not known")):
    ran = subprocess.run([program, word], capture_output=True, text=True, timeout=20)
    check(f"{word} says what to type", ran.returncode == 2 and ran.stderr.startswith(says) and "Markdown" not in ran.stderr.split("\n")[0], ran)
# -o: it is built, and a second build beside the other checks would be in their way.
ran = subprocess.run(["make", "-C", here, "-o", "build", "run"], capture_output=True, text=True, timeout=60)
check("make run without a file says what to type", ran.returncode == 2 and "make run FILE=page.md" in ran.stdout, ran)

done("safety")
