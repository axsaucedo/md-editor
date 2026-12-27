# Working in md-editor

A Markdown editor for the terminal. The page looks finished while you edit it, and the keys are Vim's. `md-editor` is a working name.

- **Keep it simple.** The simplest thing that works. Fewer files and fewer lines win. Nothing brittle, and no cleverness where existing knowledge will do.
- **Read first.** `RUN.md` is the brief, in the owner's words. `STATUS.md` says where the work is and what the owner has decided. The design record is in `.github/adrs/001-markdown-editor/`: research, ADRs, plan, learnings.
- **Nothing starts without a yes.** Each `proposed-*.md` waits for the owner. What they say goes into `STATUS.md`.
- **The file is the truth.** It stays plain Markdown, and only what the person changed is changed in it.
- **Commit eagerly, in small steps, and push.** One logical change per commit, with a conventional subject and a body that says why and how it was checked.
- **Branches.** Building happens in git worktrees under `.github/worktrees/<slug>`. The coordinator checks the result, merges with `git merge --no-ff` and removes the worktree in the same step.
- **Other repositories are read only,** the sibling projects named in `RUN.md` included. Copy what a trial needs into `tmp/`.
- **Downloads and installs wait for the owner's yes,** listed with source and size.
- **Programs of strangers never run in a pane of ph,** and neither does a browser driven from one. If the Mac's security agent kills the terminal, every session ends with it. The owner says where they run.
- **Trials run in a folder of their own under `tmp/`,** with settings of their own. Never touch the owner's settings, notes or editor configuration.
- **Builds and tests go through `ph heavy COMMAND`,** measurements of speed do not. Stop only what you started, by its process id.
- **Say what was run.** Keep apart what you ran, what you only read, and what nobody ran.
- **Writing.** Short plain sentences, present tense, no em-dashes, straight quotes, no hard-wrapped Markdown.

`.github/copilot-instructions.md` is the one real file. `AGENTS.md` and `CLAUDE.md` are symlinks to it.
