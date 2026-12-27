# Spike 3: is it really Vim?

**Question:** do the same keys do the same in Neovim and on our page?

**Answer: yes, but for four missing commands and one fault.** 180 runs on six real Markdown files, 12989 keys after which the text, the mode and the place of the cursor were the same. The table and the list of differences are in `../round-1-findings.md`.

**How it was asked.** `neovim/compare.py` types up to 40 random commands from a list of 174 into Neovim 0.11.5 and into the trial, and compares after each key. A run ends where the two part. Neovim runs without any settings of the owner, in a sandbox that cannot write elsewhere, with four blanks as one indent, as it has it for Markdown. How Neovim is asked is borrowed from the project of our Vim engine. The trial goes by the lines of the file here (`--lines`), since `j` and `k` by rows are our own.

```sh
make -C .github/adrs/001-markdown-editor/research/spikes/neovim compare A="60 1"
```

**Faults of the test itself** that were mended on the way: a Neovim that was kept from run to run remembered a last change, and a file without a line break at its end was compared wrongly.

**Not compared:** keys that depend on the size of the window, registers beyond what pasting shows, and commands that are not in the list.
