# The same keys go into Neovim 0.11.5 and into phantom-markdown, on copies of real Markdown files. After
# every key the text, the mode and the place of the cursor must be the same. A run ends where they part, and
# the command that did it is counted. Neovim has its own settings for Markdown: four blanks and no tabs.
# It ends red if they part in any kind but "own: lists", where we differ on purpose and tests/lists.py checks what we do.
#   make neovim A="RUNS SEED PAGE..."
import collections, pathlib, random, subprocess, sys

here = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(here / "tmp/check"))
import nvim

ONE = here / "target/release/phantom-markdown"
SETS = "set expandtab tabstop=4 shiftwidth=4 softtabstop=0"
KINDS = {
    "move": "h j k l w b e ge W B E gE 0 ^ $ gg G { } ( ) % + - _ 3j 2k 5l 4w 2b 3e 12G 7| fe Fa to Ta ; , * # n N g_ ma'a \x60a \x60\x60 '' <C-o> <C-i> <BS> <Space> <CR>".split(),
    "change": ["x", "X", "3x", "dw", "de", "db", "d$", "D", "dd", "2dd", "dj", "dk", "dG", "d}", "d{", "df,", "dte", "diw", "daw", "dip", "dap", "di(", "di[", "di\x60", "da\"",
               "cwnew<Esc>", "ceNEW<Esc>", "ccline<Esc>", "Cend<Esc>", "sx<Esc>", "ciwword<Esc>", "ct.x<Esc>", "rZ", "3rx", "~", "g~w", "guiw", "gUiw", "J", "3J", "gJ", ">>", "<<", ">}", "<ap", "u", "u", "u", "<C-r>", ".", "3.", "<C-a>", "<C-x>"],
    "type": ["ihello <Esc>", "a**b** <Esc>", "Astop.<Esc>", "I# <Esc>", "a[a](b)<Esc>", "a\x60c\x60<Esc>", "3ino <Esc>", "aone<BS>o<Esc>", "aone two<C-w>x<Esc>", "aab<C-u>c<Esc>", "a日本 é<Esc>", "Rover<Esc>", "a<Del><Esc>"],
    "copy": ["yy", "2yy", "yw", "y$", "Y", "yiw", "yap", "p", "P", "2p", "xp", "ddp", "\"ayy", "\"ap", "\"Ayw", "gp", "\"_dd", "ywP"],
    "select": ["vlld", "viwy", "vee~", "v$y", "Vd", "Vjy", "VjJ", "V>", "vjd", "vipy", "vapd", "<C-v>jlx", "<C-v>jIx<Esc>", "<C-v>jAy<Esc>", "<C-v>j$d", "vwcnew<Esc>", "vllrx", "vwo<Esc>", "gvd", "viwp"],
    "search and :": ["/the<CR>", "?and<CR>", "/e\\w<CR>", "/a.*b<CR>", "d/the<CR>", ":s/e/E/<CR>", ":%s/the/THE/g<CR>", ":2,5d<CR>", ":3<CR>", ":g/the/s/a/b/<CR>", "&"],
    "macro": ["qqAx<Esc>jq@q", "qwdwjq@w@@", "2@q"],
    # These are our own on purpose, or depend on how large the window is.
    "own: lists": ["oitem<Esc>", "Oitem<Esc>", "Amore<CR>next<Esc>", "A<CR><CR>out<Esc>", "ccx<CR>y<Esc>"],
}
WEIGHT = {"move": 9, "change": 7, "type": 3, "copy": 3, "select": 3, "search and :": 2, "macro": 1, "own: lists": 1}
runs, seed = int(sys.argv[1]) if len(sys.argv) > 1 else 60, int(sys.argv[2]) if len(sys.argv) > 2 else 1
pages = sys.argv[3:] or [str(here / "sample/page.md")]
same, parted, keys_same = collections.Counter(), collections.defaultdict(list), 0
ed = nvim.Nvim(fresh=True)  # a new one for each run, so that nothing is left from the one before


def key(k):
    return {"<Space>": " "}.get(k, k)


for n in range(runs):
    r = random.Random(f"{seed}/{n}")
    text = pathlib.Path(pages[n % len(pages)]).read_text()
    todo = []
    for _ in range(40):
        kind = r.choices(list(WEIGHT), WEIGHT.values())[0]
        todo.append((kind, r.choice(KINDS[kind])))
    todo.insert(0, ("move", f"{r.randint(1, text.count(chr(10)))}G"))
    f = here / "tmp/page.md"
    f.write_text(text)
    all_keys = "".join(c.replace("<Space>", " ") for _, c in todo)
    p = subprocess.run([ONE, f, "--keys", all_keys, "--lines", "--trace", "--size", "100x30"], capture_output=True, text=True, timeout=120)
    ours = [l.split("\t") for l in p.stdout.split("\n") if l.startswith("=\t")]
    ed.text(text)
    ed.call("nvim_command", SETS)
    i, before, done = 0, None, []
    for kind, c in todo:
        ok = True
        for k in nvim.tokens(c):
            ed.key(key(k))
            s = ed.state()
            o = ours[i] if i < len(ours) else ["=", "gone", "", "", ""]
            i += 1
            if s["pending"] == "1" or "cursor" not in s or s.get("cmdline"):
                continue
            now = ed.lua("return table.concat(vim.api.nvim_buf_get_lines(0, 0, -1, true), '\\n')")
            want = [s["mode"], s["cursor"], now.replace("\\", "\\\\").replace("\n", "\\n")]
            if want != [o[1], o[2], o[3]]:
                ok = False
                what = "text" if want[2] != o[3] else "cursor" if want[1] != o[2] else "mode"
                at = next((j for j, (a, b) in enumerate(zip(want[2], o[3])) if a != b), min(len(want[2]), len(o[3])))
                if what == "text":
                    what += f" ({want[2][max(0, at - 25):at + 25]!r} and {o[3][max(0, at - 25):at + 25]!r})"
                line = pathlib.Path(pages[n % len(pages)]).name
                parted[(kind, c)].append(f"{what} after {k!r} in {line} run {n}: Neovim {want[0]} {want[1]}, ours {o[1]} {o[2]}, before {before}, keys {' '.join(c for _, c in todo[:len(done) + 1])}")
                break
            keys_same += 1
            before = want[:2]
        if not ok:
            break
        same[(kind, c)] += 1
        done.append(c)
nvim.close()
ed.close()
print(f"{runs} runs, {keys_same} keys with the same text, mode and cursor")
for kind, all_c in KINDS.items():
    bad = sum(len(parted[(kind, c)]) for c in set(all_c))
    print(f"  {kind}: {len(set(all_c))} commands, {sum(same[(kind, c)] for c in set(all_c))} times the same, {bad} times not; never tried: {[c for c in dict.fromkeys(all_c) if not same[(kind, c)] and not parted[(kind, c)]]}")
for (kind, c), l in sorted(parted.items(), key=lambda x: -len(x[1])):
    if l:
        print(f"{kind} {c!r} parted {len(l)} times, was the same {same[(kind, c)]} times\n    " + "\n    ".join(l[:3]))
red = sorted({kind for (kind, _), l in parted.items() if l} - {"own: lists"})
print(f"neovim: parted in {', '.join(red)}" if red else "neovim: the same in all but our own lists")
sys.exit(bool(red))
