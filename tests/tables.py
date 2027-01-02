# A table is typed in as it is drawn: real keys, and what the file is afterwards.
import itertools, random, re, sys
from pane import here, ran

f, bad = here / "tmp/table.md", 0
T = "| Bed | What grows |\n| --- | ---: |\n| South | Tomatoes |\n| North |  |\n"
page = "before\n\n" + T + "\nafter\n"


def run(keys, text=page, *more):
    f.write_text(text)
    f.with_suffix(".notes.txt").unlink(missing_ok=True)  # a comment that a random run has left takes the keys
    p = ran("-R", f, "--keys", keys, "--trace", *more)
    steps = [l.split("\t") for l in p.stdout.splitlines() if l.startswith("=\t")]
    return steps, re.sub(r"\\(.)", lambda m: "\n" if m[1] == "n" else m[1], steps[-1][3]), p.stdout.strip().splitlines()[-1]


def check(keys, want, text=page):
    global bad
    got = run(keys, text)
    if got[1].strip("\n") != want.strip("\n"):
        bad += 1
        print(f"{keys}\n  wanted {want!r}\n  got    {got[1]!r}\n  {got[2]}")


t = lambda a, b="": page.replace(a, b)
check("/Tom<CR>iX", t("Tomatoes", "XTomatoes"))
check("/South<CR>eaern", t("South", "Southern"))
check("/South<CR>A!", t("South", "South!"))
check("/outh<CR>A!<Tab>?", t("| South | Tomatoes |", "| South! | Tomatoes? |"))
check("/South<CR>A<Tab>!<Esc>jIKale", t("Tomatoes", "Tomatoes!").replace("| North |  |", "| North | Kale |"))
check("/matoes<CR>IA ", t("Tomatoes", "A Tomatoes"))
check("/Tom<CR>A and more", t("Tomatoes", "Tomatoes and more"))
check("/South<CR>i<Tab>X", t("Tomatoes", "TomatoesX"))
check("/South<CR>i<Tab><Tab>X<Tab>Kale", t("| North |  |", "| NorthX | Kale |"))
check("/South<CR>i<Tab><S-Tab>X", t("South", "SouthX"))
check("/Bed<CR>i<S-Tab>X", t("Bed", "XBed"))
check("/Bed<CR>i<Tab><Tab>X", t("South", "SouthX"))
check("/South<CR>i<S-Tab>X", t("What grows", "What growsX"))
# A new row: Tab behind the last cell, Enter, o and O.
new = "| South | Tomatoes |\n| East | Peas |\n"
check("/North<CR>i<Tab><Tab>East<Tab>Peas", t("| North |  |\n", "| North |  |\n| East | Peas |\n"))
check("/South<CR>i<CR>East<Tab>Peas", t("| South | Tomatoes |\n", new))
check("/South<CR>oEast<Tab>Peas", t("| South | Tomatoes |\n", new))
check("/North<CR>OEast<Tab>Peas", t("| South | Tomatoes |\n", new))
check("/Bed<CR>oEast<Tab>Peas", t("| South |", "| East | Peas |\n| South |"))
check("/Bed<CR>i<CR>East<Tab>Peas", t("| South |", "| East | Peas |\n| South |"))
check("/North<CR>i<CR><CR>text", t("| North |  |\n", "| North |  |\n\ntext\n"))
check("/South<CR>dd", t("| South | Tomatoes |\n"))
check("/South<CR>yyp", t("| South | Tomatoes |\n", "| South | Tomatoes |\n" * 2))
# The signs between the cells stay, whatever one deletes.
check("/Tom<CR>i<BS><BS><BS>", page)
check("/South<CR>ea<Del><Del>", page)
check("/South<CR>ea<BS><BS><BS><BS><BS><BS><BS>X", t("South", "X"))
check("/Tom<CR>ea<C-w>X", t("Tomatoes", "X"))
check("/Tom<CR>ea<C-u>X", t("Tomatoes", "X"))
check("/South<CR>D", t("| South |", "|  |"))
check("/outh<CR>D", t("South", "S"))
# While one reads C comments on the whole page, so l and h lead to normal mode first.
check("/outh<CR>lhc$X", t("South", "SX"))
check("/outh<CR>lhd$", t("South", "S"))
check("/South<CR>cwX", t("South", "X"))
check("/North<CR>wiKale", t("| North |  |", "| North | Kale |"))
check("/South<CR>i<Right><Right><Right><Right><Right><Right>X", t("Tomatoes", "XTomatoes"))
check("/Tom<CR>i<Left>X", t("South", "SouthX"))
# As it is written by hand, | goes to the next cell.
check("/North<CR>o| East | Peas |", t("| North |  |\n", "| North |  |\n| East | Peas |\n"))
check("/South<CR>eaa\\|b", t("South", "Southa\\|b"))
check("o<CR>| a | b |<CR>| - | - |<CR>c<Tab>d", "before\n\n| a | b |\n| - | - |\n| c | d |\n\n" + T + "\nafter\n")
check("/South<CR>i<Tab>**x**", t("Tomatoes", "Tomatoes**x**"))
# A row that is too short gets its cell, and other forms of tables stay what they are.
check("/x<CR>i<Tab>Y", "| a | b |\n| - | - |\n| x | Y |\n", "| a | b |\n| - | - |\n| x |\n")
check("/x<CR>i<Tab>Y", "a | b\n- | -\nx | zY\n", "a | b\n- | -\nx | z\n")
check("/x<CR>i<CR>Y<Tab>Z", "> | a | b |\n> | - | - |\n> | x | z |\n> | Y | Z |\n", "> | a | b |\n> | - | - |\n> | x | z |\n")
check("/x<CR>i<CR>Y<Tab>Z", "- | a | b |\n  | - | - |\n  | x | z |\n  | Y | Z |\n", "- | a | b |\n  | - | - |\n  | x | z |\n")
# Signs right behind the | are one word with it in Vim, and Ctrl-W stays in the cell.
for sign in ("*", "**", "*)"):
    check("/y<CR>i<S-Tab><C-w>", "| a | b |\n| - | - |\n| | y |\n", f"| a | b |\n| - | - |\n|{sign} | y |\n")
check("/y<CR>i<S-Tab><C-w>", "| a | b |\n| - | - |\n|x  | y |\n", "| a | b |\n| - | - |\n|x * | y |\n")
check("/South<CR>eaX<Esc>u", page)
check("/South<CR>oX<Esc>uuu", page)
# The second row below a table that has no signs is one of it too, and the cursor stays off the blank before its words.
for keys in ("/two<CR>i<Left>X", "/two<CR>i<Left><Left><Left>X", "/two<CR>i<Home>X"):
    check(keys, "| a | b |\n| - | - |\n| x | y |\n one\n Xtwo\n", "| a | b |\n| - | - |\n| x | y |\n one\n two\n")
# Any keys in any order: the number of cells in a row stays, the lines around it too, and undo brings all back.
seed = int(sys.argv[2]) if len(sys.argv) > 2 else random.randrange(10**6)
count = lambda l: l.replace("\\|", "").count("|")
keys = ["a", "x", " ", "é", "|", "*", "<Tab>", "<S-Tab>", "<CR>", "<BS>", "<Del>", "<Left>", "<Right>", "<Up>", "<Down>", "<C-w>", "<Home>", "<End>", "<Esc>A", "<Esc>I", "<Esc>D", "<Esc>c$", "<Esc>x", "<Esc>o", "<Esc>hi", "<Esc>la", "i"]
for i in range(int(sys.argv[1]) if len(sys.argv) > 1 else 60):
    r = random.Random(seed + i)
    ks = "/South<CR>i" + "".join(r.choice(keys) for _ in range(40))
    steps, text, last = run(ks)
    # A key in a cell leaves every row with its signs. On the line of dashes or outside of the table it is Vim's own.
    lines = [re.sub(r"\\(.)", lambda m: "\n" if m[1] == "n" else m[1], s[3]).split("\n") for s in steps]
    row = lambda l: l.startswith("|") and count(l) == 3 and "---" not in l
    for n in range(1, len(steps)):
        at = int(steps[n - 1][2].split()[0]) - 1
        was, now = lines[n - 1], lines[n]
        table = "| --- | ---: |" in was and "" not in [l.strip() for l in was[2:at]]
        # Right below a point of a list it is no table, but more words of that point.
        table = table and not any(re.match(r"\s*([-*+]|\d+[.)])\s", l) for l in itertools.takewhile(str.strip, reversed(was[:was.index("| --- | ---: |") - 1])))
        # A line that is only | ends a table, as on GitHub, and what stands below it is text.
        table = table and "|" not in [l.strip() for l in was[2:at]]
        # Behind four blanks the head is code, and what stands above it is no row, also with the same signs.
        table = table and not was[was.index("| --- | ---: |") - 1].startswith("    ") and at >= was.index("| --- | ---: |") - 1
        # Without words right above the dashes there is no head, so no table either.
        table = table and was[was.index("| --- | ---: |") - 1].strip()
        if table and at < len(was) and row(was[at]) and (sum(map(row, now)) < sum(map(row, was)) - (not re.sub(r"[| ]", "", was[at])) or "| --- | ---: |" not in now):
            bad += 1
            print(f"seed {seed + i}: {ks}")
            for s in steps[max(0, n - 3):n + 1]:
                print("   ", s[1:4])
            break
    if "on something hidden 0 times" not in last:
        bad += 1
        print(f"seed {seed + i}: {ks}\n  {last}")
print("tables:", f"{bad} bad" if bad else "all good")
raise SystemExit(bad > 0)
