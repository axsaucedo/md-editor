# What we learned while building the first version

- **A test that presses random keys does what the keys do.** Enter opens links, so `random_keys.py` opened one of our pictures in Preview about 9 times before we saw it. Every test now has stand-ins for opening, for the clipboard and for the folder of unsaved words.
- **A whole save can leave a file beside the page.** Ended in the middle, it left `.page.md.PID.new` in 1 to 4 of 15 to 25 runs. The page was whole each time. The next opening takes away what a program that no longer runs has left.
- **A whole save makes a new file,** so the rights, the tags, links and second names have to be carried over. `copyfile` of the Mac does the first two. With two names for one file, it is written in place, which is not whole if it is ended just then.
- **Keeping every key is cheap.** The unsaved text is written after each key, and 95 of 100 keys are still on the screen within 6 ms, on a page of 3100 lines too.
- **When somebody else writes the page and it is taken over, the undo of before is gone.** The same with `:e!`, where Vim keeps it. The engine has no way to put in a new text as one step. Worth asking of `rustvim`.
- **The clipboard needs the host.** The engine has `"+` as a register in our patch, and the editor asks the Mac just before it is used. A macro that pastes from `"+` gets what was there when the macro began.
- **A lock is a list of what may pass, and it needs random keys to test it.** Reading the code I thought it was closed. The test found `dap` (the `d` was refused, and then `a` began to type), `3"add`, `"b"add`, and a move of the cursor in the middle of a command.
- **Comments as boxes in the page are less code than a panel below it,** and they look the same while one reads and edits.
