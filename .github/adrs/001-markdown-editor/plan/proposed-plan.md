# Proposal: the first version

**The first version is the trial you have in your hand, made safe for your real files, and started with one command.** It adds little that you can see. What it adds is that you can trust it with a page that matters.

It waits for your word. Nothing of it is built yet.

## What it is

You type `md-editor notes.md` in a pane. The finished page opens, you edit it with Vim's keys, `:w` saves and `:q` leaves. The name is a working name.

![The trial, which is what the first version looks like](../research/spikes/pictures/one-page.png)

## Two things to decide

**1. Vim's keys come from `rustvim`, our own engine.** It gave the same as Neovim for 12989 keys in the last spike. The alternative is to run Neovim itself behind the page: every command would be there, but everyone needs Neovim installed, and there are two programs to keep in step. I recommend `rustvim`.

**2. The page is drawn by the small drawer of the trial.** The alternative is engine-2d, which takes ten times the memory and has no italics. I recommend our own drawer.

After your yes, both go into one short decision record.

**The marks stay open.** You have not chosen yet, so the first version has both ways, as the trial does. `Tab` switches, and the name of the one that is on stands at the bottom. When you know which one you like, the other goes.

## What it holds

**All that the trial has:** titles, paragraphs, bold, italic, links, lists, tasks, quotes and code, lists that go on by themselves, search, undo and the mouse wheel.

**New, so that it is safe:**

- **A save is whole or not at all.** The trial writes straight into your file, so a crash at the wrong moment could leave half of it.
- **Nothing you typed is lost** when the pane closes or the program falls over. The unsaved text is kept beside, and the next start offers it. The trial loses it.
- **`:e!` takes the file from the disk again,** for when an agent has changed it while you had it open. The trial only refuses to write over it.
- **A file with a byte order mark opens.** That is an invisible sign at the start of some files from Windows. The trial falls over on it. I found that today.

**New, so that you can use it through the day:**

- **`"+y` copies to the Mac's clipboard,** as in Neovim. The page is a picture, so the terminal cannot select text in it. Pasting works already.
- **`gx` opens the link under the cursor,** also Neovim's key.
- **The missing keys:** `:d`, `:g`, `Ctrl-A`, `Ctrl-X`, and the fault in `Ctrl-O`. They belong into `rustvim`, which is a project of its own. If they are not there in time, the first version comes without them and says so.

**Not in it:** tables, diagrams and pictures drawn as such, more than one file, settings, and other colours. A table is not lost: it shows as plain text, and you can edit it.

![How a table looks for now](table-for-now.png)

## How it is built

Three steps. After each one there is something you can open.

1. **A program of its own.** The code moves out of the spike to the top of the repository, on today's `rustvim`. All checks of the spikes come along.
2. **Safe with real files.** The four points above.
3. **Good for the day.** The clipboard, `gx`, the missing keys, and a README of one page.

I tried the first step in a copy today: the trial builds on today's `rustvim` with my small patch, and the checks for lists, mouse, pasting and saving all pass.

## How we know that it works

- **Your files stay yours.** Every Markdown file of six of our projects is opened, and what would be saved has to be the same to the byte. In the trial that holds today for all 537. Then one word is changed in each, and only that word may differ.
- **It cannot lose text.** A test ends the program by force while it types and while it saves, many times, and looks at what is left.
- **It is still Vim.** The same keys go into Neovim and into ours, as in spike 3.
- **It stays quick.** 95 of 100 keys within 16 ms. In the trial today a page of 2960 lines opens in a quarter of a second, and one of 11840 lines in 0.9 seconds.
- **You use it for a day** on real notes. That is the test that counts.

**It has failed** if you go back to your old editor for a page without tables, and the reason is not on the list of what is left out.

## What needs your yes besides

- **One download, later:** `rustvim-engine` from crates.io, about 0.4 MB of source, once it is published there and has my patch. Until then I use a copy from our own repository. All else is on your Mac already.
- **One install, at the end:** `make install` puts the one program, about 1.5 MB, into `~/.local/bin`. You run it or tell me to. Before that, it starts with `make run FILE=...`.
- **It works in Ghostty and kitty only,** and in ph inside them, since real type needs pictures in the terminal. Nobody has tried it in kitty, which is not on this Mac. You have not said whether that is fine. I assume yes.

## To review today

**Open one of your own pages in the trial,** and write in it for ten minutes. It works on a copy, so your file stays as it is. In a new pane, with the whole path of your page:

```sh
make -C md-editor try PAGE=RUN.md
```

Press `Tab` now and then, and see which way of the marks you forget about. That is the right one.

Then three answers:

1. **May I build the first version as it stands here?**
2. **Is something missing that would stop you from using it for a day?** Tables are my guess. If so, they come in as a fourth step.
3. **Which way of the marks,** if you know by now? If not, both stay.
