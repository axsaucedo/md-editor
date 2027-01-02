# A real click on a link inside of ph: a daemon of our own with a folder and a socket of its own, and a window that sends
# what a terminal sends. The ph that is used now is not touched, and what is started here is ended by its process id.
import base64, json, os, pathlib, re, select, shutil, signal, socket, subprocess, time
from pane import here

ph, folder, sock = shutil.which("ph"), here / "tmp/ph", pathlib.Path(f"/tmp/phantom-markdown-{os.getpid()}.s")
if not ph:
    raise SystemExit("in ph: not here, not tried")
shutil.rmtree(folder, ignore_errors=True)
folder.mkdir(parents=True)
# PH_STORES: or the daemon would read all sessions of whoever runs this, some GB each time.
env = {k: v for k, v in os.environ.items() if not k.startswith("PH_")} | {"PH_DIR": str(folder), "PH_STORES": str(folder), "PH_SOCK": str(sock), "PH_NOTIFY_DRY": str(folder / "banners"), "PH_CAFFEINATE": "/usr/bin/true", "PH_NO_PHANTOM": "1", "PH_DEFAULT_CMD": "/bin/sh", "PH_VIEW_OPEN": str(here / "tmp/open.sh")}
(folder / "one.md").write_text("[there](two.md) and more words\n\nend\n")
(folder / "two.md").write_text("# Two\n\nwords\n")
wide, high, bad = 16, 33, 0
daemon = subprocess.Popen([ph, "daemon", str(sock), str(folder / "layout.json"), str(folder / "log.jsonl")], env=env, cwd=folder, stdin=subprocess.DEVNULL, stdout=open(folder / "daemon.log", "w"), stderr=subprocess.STDOUT)


def run(*args):
    return subprocess.run([ph, *map(str, args)], env=env, cwd=folder, capture_output=True, text=True)


def window(kind, data):
    s.sendall(kind + len(data).to_bytes(4, "big") + data)


def rest(seconds):
    """What ph sends to the window in that time."""
    end, got = time.time() + seconds, b""
    while time.time() < end:
        if select.select([s], [], [], 0.05)[0]:
            got += s.recv(1 << 16)
    return got


def pane():
    with socket.socket(socket.AF_UNIX) as ask:
        ask.connect(str(sock))
        req = json.dumps({"op": "state"}).encode()
        ask.sendall(b"J" + len(req).to_bytes(4, "big") + req)
        got = b""
        while len(got) < 5 or len(got) < 5 + int.from_bytes(got[1:5], "big"):
            got += ask.recv(1 << 16)
    snapshot = json.loads(json.loads(got[5:])["text"])
    return next(p for t in snapshot["tabs"] for p in t["panes"] if p["name"] == "page")


try:
    for _ in range(100):
        if sock.exists():
            break
        time.sleep(0.1)
    # The number of its protocol, which it says to a window that speaks another.
    with socket.socket(socket.AF_UNIX) as s:
        s.connect(str(sock))
        window(b"J", json.dumps({"op": "ui", "cols": 80, "rows": 24, "v": 0}).encode())
        speaks = json.loads(s.recv(1 << 16)[5:])["v"]
    for name, moved in (("still", 0), ("with a hand that shakes", 8)):
        s = socket.socket(socket.AF_UNIX)
        s.connect(str(sock))
        facts = {"fg": "", "bg": "", "cursor": "", "palette": [], "cell_w": wide, "cell_h": high}
        window(b"J", json.dumps({"op": "ui", "cols": 130, "rows": 50, "pane": "", "ascii": False, "kitty": True, "shader": False, "other_shader": False, "pictures": True, "tty": "", "hint": None, "cwd": str(folder), "facts": facts, "v": speaks}).encode())
        rest(1)
        run("new", "-n", "page", here / "target/release/phantom-markdown", "-M", folder / "one.md")
        rest(2)
        p = pane()
        # The link is in the first row of words, 8 cells from the left.
        x, y = p["x"] + 8, p["y"] + 1
        x, y = x * wide + 5, y * high + 20
        shakes = f"\x1b[<32;{x + moved};{y + 1}M" if moved else ""
        window(b"I", f"\x1b[<0;{x};{y}M{shakes}\x1b[<0;{x + moved};{y}m".encode())
        rest(1)
        foot = run("read", "page").stdout
        if "two.md" not in foot:
            bad += 1
            print(f"a click on a link inside of ph, {name}:", repr(foot[-300:]))
        # What is copied goes through ph to the terminal around it, each time.
        copied = lambda out: [base64.b64decode(w).decode() for w in re.findall(rb"\x1b\]52;c;([^\x1b\x07]*)", out)]
        window(b"I", b"\x7f")
        rest(0.7)
        for way, keys in (("V and y", b"ggVy"), ("V and y, again", b"ggVy"), ("v and y", b"ggv$y"), ("yy", b"ggyy")):
            window(b"I", keys)
            out = copied(rest(1))
            if out != ["there and more words"]:
                bad += 1
                print(f"copied inside of ph, {way}:", out, repr(run("read", "page").stdout[-200:]))
        run("close", "page")
        rest(0.5)
        s.close()
finally:
    daemon.send_signal(signal.SIGTERM)
    try:
        daemon.wait(5)
    except subprocess.TimeoutExpired:
        daemon.kill()
    sock.unlink(missing_ok=True)
print("in ph:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
