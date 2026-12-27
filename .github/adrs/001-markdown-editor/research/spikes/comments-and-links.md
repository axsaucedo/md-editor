# Spikes 4 and 5: comments, a third way of the marks, and links

**All three work, and I would take all three into the first version.** Try them, on copies:

```sh
make -C md-editor try
```

![A comment on the last words of a paragraph, and a link](pictures/comment-and-link.png)

## Comments

| You want | You press |
|---|---|
| Comment on some words | Select with the mouse, or with `v` or `V`, then **Enter**, and write. Enter keeps it |
| Comment on the paragraph | **Enter**, with nothing selected |
| Read one | Go onto it. It stands at the bottom of the screen |
| Change one | **Enter** on it |
| Remove one | **Enter** on it, `Ctrl-U`, **Enter** |
| Go to the next, or back | `]c`, `[c` |

**Why Enter.** `c` changes text in Vim, and that is a key you use all day. Enter only goes one line down in Vim, which `j` does too. It is one key, in every mode, and the same key keeps what you wrote. `:Rows` gives Vim's own Enter back.

**Where they are.** In a file beside the page, `plan.notes.txt` for `plan.md`, in the form that ph view writes, so an agent reads both alike. Never in the page itself. If an agent removes a comment there or adds one, it changes on your screen too, within half a second.

**They stay with their words.** You can write above them, change the words, delete the paragraph and undo it: the comment is there again. Each `:w` writes the new line numbers.

## Marks only while you type

`Tab` now goes through three ways, and the name of the one that is on stands at the bottom: one at a time, whole paragraph, only while typing.

**In the third way the page keeps still while you move and select.** The marks come with `i` and go with Escape.

**The price:** the marks are in the file although you do not see them. So `w` jumps over them, which feels right. But `dw` on a bold word removes the word and leaves its stars, as Vim does with what is there. You see them only when you type.

## Links

A click or **Enter** on a link opens it, as in ph view. A Markdown page opens here, at its title if the link names one, and **Backspace** comes back to where you were. Anything else opens outside. `gx` does the same, and `]l` and `[l` go from link to link. While the cursor is on a link, the last row says where it leads.

**Two differences to ph view.** To put the cursor into the words of a link, click beside it or go there by keys, since a click opens it. And a page that you changed must be written first: the link says so and waits.

**When a link has a comment too,** Enter opens the link, unless you came with `]c`.

## What was run

- **Run:** 20 sessions through a real terminal connection, with the mouse, comments, links and a file that somebody else changes meanwhile. 90 runs of 120 random commands in all three ways of the marks, none bad. The 36 cases for lists. 40 runs against Neovim: the same as before.
- **Speed:** half of the keys within 3 ms and 95 of 100 within 6.4 ms, on a page of 592 lines and a very busy Mac.
- **Not checked:** whether ph view can read these files back. It only writes such files. And how it feels, which is yours.
