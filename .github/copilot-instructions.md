# Working in phantom-markdown

A Markdown editor for the terminal. The page looks finished while you edit it, and the keys are Vim's. ph (phantom-factory) shows its pages with it.

- **Keep it simple.** The simplest thing that works. Fewer files and fewer lines win. Nothing brittle, and no cleverness where existing knowledge will do.
- **Architecture.** `adrs/README.md` is the architecture as it is and the single source of truth. A change that alters a decision edits it in the same change. If it disagrees with the code, the code wins: fix the file.
- **Read first.** What was tried and measured on the way is in `.github/adrs/001-markdown-editor/`: research, plan, learnings.
- **The file is the truth.** It stays plain Markdown, and only what the person changed is changed in it. Never lose what somebody typed.
- **A page may come from a stranger.** Its text never reaches the terminal as a command, and its links open only what is safe.
- **Vim decides.** What a key does is what Neovim does. `make neovim` compares the two. A fault of the engine is mended in [rustvim](https://github.com/axsaucedo/rustvim), and then `VIM_AT` in the Makefile moves.
- **Never weaken, skip or delete a check to make it pass.** After a change of the look, `LOOK=write python3 tests/look.py` draws the pictures again, and then you look at each.
- **Commit eagerly, in small steps.** One logical change per commit, with a conventional subject and a body that says why and how it was checked.
- **Trials run in a folder of their own under `tmp/`.** Never touch the settings, notes or editor configuration of a person.
- **Say what was run.** Keep apart what you ran, what you only read, and what nobody ran.
- **Writing.** Short plain sentences, present tense, no em-dashes, straight quotes, no hard-wrapped Markdown.

Run everything through `make`: `setup` once, then `build`, `run`, `test` (about four minutes), `lint`, `speed`.

`.github/copilot-instructions.md` is the one real file. `AGENTS.md` and `CLAUDE.md` are symlinks to it.
