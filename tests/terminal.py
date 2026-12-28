# What only a terminal has: the mouse, a paste, the line at the bottom, and saving. Through a real pty.
#   python3 tests/terminal.py
import re, time
from pane import Pane, clip, here, opened, where

bad = 0
notes = here / "tmp/hands.notes.txt"
said = lambda p=notes: p.read_text() if p.exists() else ""
(here / "tmp/other.md").write_text("# Other\n\ntext\n\n## Part Two\n\n[home](hands.md)\n")


def session(name, text, steps):
    """Type each step, and look at the file and the last line at the bottom after each."""
    global bad
    f = here / "tmp/hands.md"
    for old in (f, notes, opened):
        old.unlink(missing_ok=True)
    if text is not None:
        f.write_text(text)
    p = Pane(f)
    for keys, look in steps:
        if callable(keys):
            keys(f)
            keys = ""
        foot = p.type(keys)
        # What another program is asked to do may take a moment, more so when the scripts run beside each other.
        for _ in range(40):
            now = f.read_text() if f.exists() else None
            if look(now, foot):
                break
            foot = p.type("", 0.3)
        else:
            bad += 1
            print(f"{name}: not after {keys!r}: {foot!r} {now!r}")
    p.close()


click = lambda x, y: f"\x1b[<0;{x};{y}M\x1b[<0;{x};{y}m"
session("a click ticks a task", "- [ ] a\n- [x] b\n", [(click(127, 60) + ":w\r", lambda t, b: t == "- [x] a\n- [x] b\n"), (click(127, 115) + ":w\r", lambda t, b: t == "- [x] a\n- [ ] b\n")])
session("a paste is put in as it is", "x\n", [("A\x1b[200~- a\n  - b\n\tc\x1b[201~\x1b:w\r", lambda t, b: t == "x- a\n  - b\n    c\n"), ("u:w\r", lambda t, b: t == "x\n")])
session("a paste outside of insert mode", "x\n", [("\x1b[200~ab\x1b[201~:w\r", lambda t, b: t == "xab\n")])
session("a file that changed on the disk", "a\n", [("x", lambda t, b: "[+]" in b), (lambda f: f.write_text("other\n"), lambda t, b: True), (":w\r", lambda t, b: t == "other\n" and "somebody else" in b), (":w!\r", lambda t, b: t == "\n" and "written" in b)])
session("a new file", None, [("ihello\x1b", lambda t, b: t is None), (":w\r", lambda t, b: t == "hello\n")])
session(":q does not lose what is not written", "a\n", [("x:q\r", lambda t, b: "not written yet" in b)])
session("the wheel moves the view and not the cursor", "\n\n".join(f"line {i}" for i in range(80)) + "\n", [("10j", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M", lambda t, b: "11/159" in b), ("\x1b[<65;300;300M" * 60, lambda t, b: "11/159" not in b)])
drag = lambda a, b, y=60: f"\x1b[<0;{a};{y}M\x1b[<32;{(a + b) // 2};{y}M\x1b[<32;{b};{y}M\x1b[<0;{b};{y}m"
words = "one two three four\n\nfive **six** seven\n"

def notes_are(*lines):
    """The whole notes file, with only the name of the page in place of its path."""
    return lambda t, b: re.sub(r"(?m)^\S*hands\.md:", "p:", said()).splitlines() == list(lines)


session("the mouse selects, Enter comments", words, [(drag(104, 200) + "\r", lambda t, b: True), ("hey\r", lambda t, b: re.search(r"hands\.md:1: hey\n    > one t", said())), (":q\r", lambda t, b: t == words)])
session("v and Enter, also over marks, on two lines", words, [("wve\rshort\x1b\ror more\r", notes_are("p:1: short", "    or more", "    > two")), ("3GwvE\rbold\r", notes_are("p:1: short", "    or more", "    > two", "p:3: bold", "    > six"))])
session("V takes the whole line", words, [("V\rno\r", notes_are("p:1: no", "    > one two three four"))])
session("a comment goes with its words, and :w writes the line", words, [("3Gwviw\rx\r", notes_are("p:3: x", "    > six")), ("ggOnew\x1b:w\r", lambda t, b: ":4: x" in said())])
session("a comment is changed and removed", words, [("wviw\rfirst\r", notes_are("p:1: first", "    > two")), ("k\r more\r", notes_are("p:1: first more", "    > two")), ("\r\x15\r", lambda t, b: not notes.exists())])
session("words that are gone and come back keep their comment", words, [("wviw\rx\r", lambda t, b: True), ("dd:w\r", notes_are("p:1: x", "    > two")), ("u:w\r", notes_are("p:1: x", "    > two")), ("]c\r y\r", notes_are("p:1: x y", "    > two"))])
session("next and back", words, [("viw\ra\r3Gviw\rb\r", lambda t, b: True), ("gg]c", lambda t, b: "3/3" in b), ("]c", lambda t, b: "1/3" in b), ("[c", lambda t, b: "3/3" in b)])
session("somebody else writes the comments", words, [(lambda f: notes.write_text("hands.md:3: from an agent\n    > six\nother.md:1: elsewhere\n    > text\n"), lambda t, b: True), ("j", lambda t, b: "1 comment" in b), ("ggviw\rmine\r", lambda t, b: "other.md:1: elsewhere\n    > text\n" in said() and "from an agent" in said() and "mine" in said())])
session("a link opens another page and Backspace comes back", "a [there](other.md#part-two) b\n", [("w\r", lambda t, b: "COMMENT" in b and "hands.md" in b), ("\x1b", lambda t, b: True), ("\t\r", lambda t, b: "other.md" in b and "5/7" in b), ("\x7f", lambda t, b: "hands.md" in b and "1/1" in b), ("]l\r", lambda t, b: "other.md" in b)])
session("a click on a link", "[there](other.md) b\n", [("G$", lambda t, b: True), (click(110, 60), lambda t, b: "other.md" in b)])
session("links that lead outside, or nowhere", "[a](https://x.y/z) [b](no.md)\n", [("\t", lambda t, b: said(opened) == "" and "Enter opens https://x.y/z" in b), ("\r", lambda t, b: said(opened) == "https://x.y/z\n" and "opened https://x.y/z" in b), ("\t\r", lambda t, b: "there is no no.md" in b)])
(here / "tmp/hands.md").write_text("[a](https://x.y/\N{RIGHT-TO-LEFT OVERRIDE}" + "a" * 60 + ") b\n")
p = Pane("-R", here / "tmp/hands.md")
foot = p.type("\t")
if "Enter opens https://x.y/aaa" not in foot or "aaa..." not in foot:
    bad += 1
    print(f"a long address is cut and says so: {foot!r}")
p.close()
session("a link is opened from no folder of the page", "[a](https://x.y/z) b\n", [("\t\r", lambda t, b: said(opened) == "https://x.y/z\n" and said(where) == "/\n")])
session("Enter opens only right after Tab", "[aa](https://x.y/z) b\n", [("\tl\r", lambda t, b: said(opened) == "" and "COMMENT" in b)])
session("by mouse it is the same", "[x.y](https://bad.y/z) b\n", [(click(110, 60), lambda t, b: said(opened) == "https://bad.y/z\n" and "opened https://bad.y/z" in b)])
session("words that say where it leads", "<https://x.y/z> <a@b.c>\n", [("\t\r", lambda t, b: said(opened) == "https://x.y/z\n"), ("\t\r", lambda t, b: "mailto:a@b.c" in said(opened))])
for leads in ("file:///etc/hosts", "FILE:///etc/hosts", "javascript:alert(1)", "x-apple.systempreferences:a", "ssh://a", "http2:a"):
    session(f"never opened: {leads}", f"[a]({leads}) b\n", [("\t\r\r", lambda t, b: said(opened) == "" and ("not opened" in b or "there is no" in b) and "hands.md" in b)])
session("nor a folder or a program", "[a](/Applications) [b](/bin/ls)\n", [("\t\r\r", lambda t, b: said(opened) == "" and "not a file" in b), ("\t\r\r", lambda t, b: said(opened) == "" and "not text" in b)])
far = here / "tmp/far"
far.mkdir(exist_ok=True)
(far / "square.png").write_bytes((here / "tests/looks/square.png").read_bytes())
session("a file for a viewer opens there", "[a](far/square.png) b\n", [("\t\r", lambda t, b: said(opened).endswith("tmp/far/square.png\n"))])
session("a comment stays with its words when somebody else writes the page", words, [("3Gwviw\rx\r", notes_are("p:3: x", "    > six")), (lambda f: f.write_text("# new\n\n" + words), lambda t, b: True), ("", lambda t, b: "somebody else" in b), ("]c", lambda t, b: "5/5" in b), (":w\r", notes_are("p:5: x", "    > six"))])
holds = lambda what: lambda t, b: clip.read_text() == what
session("the clipboard", "one é two\n\nb\n", [('"+yy', holds("one é two\n")), ('w"+yiw', holds("é")), ('viw"*d', holds("é")), ('G"+yl', holds("b")), ("yy", holds("b"))])
session("words from elsewhere", "a\n", [(lambda f: clip.write_text("x é"), lambda t, b: True), ('"+p:w\r', lambda t, b: t == "ax é\n"), (lambda f: clip.write_text("line\n"), lambda t, b: True), ('.:w\r', lambda t, b: t == "ax é\nline\n"), ('A\x12+\x1b:w\r', lambda t, b: t.startswith("ax é\nlineline\n"))])
session("a page that is not written waits until one comes back", "[a](other.md) b\n", [("A!\x1b]l\r", lambda t, b: "other.md" in b and t == "[a](other.md) b\n"), ("\x7f", lambda t, b: "hands.md [+]" in b), (":w\r", lambda t, b: t == "[a](other.md) b!\n")])
note = "0123456789abcdef" * 2
(here / f"tmp/{note}.md").write_text("words\n\n# My **first** note\n")
session("a link of Joplin's form opens the note, which is called by its title", f"[a](:/{note}) [b](:/{'f' * 32})\n", [("\t\r", lambda t, b: "My first note" in b and note not in b), ("\x7f", lambda t, b: "hands.md" in b), ("\t\r", lambda t, b: f"there is no {'f' * 32}.md" in b)])
print("in a terminal: all good" if not bad else f"in a terminal: {bad} bad")
raise SystemExit(bad > 0)
