# Proposed research: a finished page that you edit with Vim's keys

You want to open a Markdown file in the terminal, see the finished page, and edit that page as if it were Vim. There is one view, with no source beside it.

So far I have only read: our four projects, the documentation of the closest editors, and part of the source of VS Code's editor. I have run none of them for this. What I say about them is what their authors say.

## Something close exists already

[edamame](https://github.com/mijowi/edamame) is a Markdown editor for the terminal, written in Rust, with 167 stars and a commit from two days ago. The page stays rendered while you edit, tables are drawn as grids, and it has a Vim mode. **You should try it before we build anything.**

By its own documentation it differs from what you describe in three ways:

- **The line you are on turns back into source.** You see `**bold**` and `[text](address)` there, and the finished page everywhere else.
- **It has part of Vim.** There is no `.`, no macros, no marks, no named registers and no visual block.
- **Everything is in the terminal's own letters.** So a heading can be bold and coloured, but not larger.

Our idea is worth building only if those three matter to you in the hand. That is the first thing to find out.

## What the others do

| | What you see where the cursor is | Vim's keys |
|---|---|---|
| **VS Code's own Markdown Editor**, in the version 1.134 on your Mac | To be seen in the trial. It keeps the source text as the truth, and the page is a view of it | I found none in what I read |
| **Obsidian**, live preview | The marks appear around the cursor | Yes, and its forum is full of trouble: `j` jumps over tables, and hidden marks surprise people |
| **Neovim** with `render-markdown.nvim` or `markview.nvim` | The line of the cursor shows its source | All of Vim, since it is Neovim. One size of letters |
| **mdit** and **markdown-reader**, in the terminal | The whole block turns back into source | None in mdit, a few in the other |

I think the VS Code editor is the one you mean. It is new this year. To open it: right-click a `.md` file, "Open With...", "Markdown Editor".

Nearly all of them give the same answer to the hard question: near the cursor, show the source. None that I found lets you use Vim on the finished page itself.

## The hard question: what do Vim's keys mean on a page?

Vim works on lines of text. A page has hidden marks, paragraphs that wrap, and tables. This is what I would try first, and the trial is there to prove it wrong:

| You press | On the page | Why it is a question |
|---|---|---|
| `w`, `l`, `f` | Go over the letters you see. Hidden marks are skipped | Else the cursor stops at places you cannot see |
| `j`, `k` | One line down as you see it | In the file a paragraph is often one long line, and Vim would jump over all of it |
| `dd` | Takes the whole heading, list item, table row or paragraph | It is one line in the file, but may be five on the screen |
| `cw` on a bold word | The new word is bold too | The marks stay, although you cannot see them |
| `dw` on the only bold word | The word goes, and its empty `****` with it | Else rubbish stays in the file |
| `ci*` | Changes what is inside the bold | Vim has no such command. It would be ours |
| `w`, `cw` in a table | Stay in the cell, and the columns fit themselves again | |
| Visual block | A column as you see it | In the file the columns may not stand in line |
| `u` | One step of Vim. Marks that appear or hide are never a step | |

**When do you see the marks?** There are three answers, and I would build all three into the first trial with a key to switch between them:

1. **Never.** The page is always finished. Bold is made with a command.
2. **On the line you are on,** as nearly everyone does it.
3. **Only while you type.** In normal mode the page is finished, and `i` opens the line you are on.

My guess is the third. Vim already has one mode for moving and one for typing, and the other editors do not use that. The risk is that the text jumps each time you press `i`.

## How it is drawn

| | Real type, as pictures | The terminal's own letters |
|---|---|---|
| Looks like | `ph view` | edamame, or Neovim with a plugin |
| Headings | Truly larger | Bold and coloured |
| Cursor and selection | We draw them | The terminal does |
| Works in | Ghostty and kitty, and in ph | Every terminal |
| Speed | To be measured | Not a worry |

Speed is the risk with pictures. `ph view` was measured at 65 ms to lay out one long page, and 1 to 2 ms to draw a strip of it. For reading that is fine. For typing, 65 ms after each key is too slow, so only the paragraph that changed may be laid out again.

There is a third way on paper, where the terminal itself draws larger letters. Ghostty's [request for it](https://github.com/ghostty-org/ghostty/issues/10333) is still open, so I leave it out.

**I propose pictures.** Letters in the terminal exist already, and the look is what you judge by.

## What we have

- **`rvim`, our Vim engine,** does the keys. It ends as Neovim does in 99.81% of 7,918 cases. It knows lines of text and no page. A host cannot place its cursor yet, and it has no scrolling and no `gq`.
- **`ph view`** draws the page. It knows where each letter stands on the screen, but only at which line of the file its block starts. An editor needs the exact place in the file for every letter.
- **`engine-2d`** can draw this too. It is made for things that move, so I would not start there.
- **`knowledge-base`** already opens pages in the editor you set. This one could be that editor, with no change there.

```mermaid
flowchart LR
  K[Your key] --> E[Vim engine]
  E --> T[Text of the file]
  T --> P[Finished page]
  P --> M[Map from letters to places in the file]
  M --> E
```

The map is the new part. The rest exists in some form.

**The file stays true** because the text is what we edit, and the page is only a view of it. We never write a file from the page. The check is simple: outside of your change, every byte is the same as before.

## Three spikes

**1. The page in your hand.** This comes first, and you get it to try. One real page, drawn as `ph view` draws it, with a cursor and our engine behind it: moving, `cw`, `dd`, typing, undo, a heading, a list and a table. One key switches between the three answers about the marks. It also measures the time from a key to the new picture. It works on copies in `tmp/` and is thrown away afterwards.

**2. The others, on the same page.** The same ten small tasks in edamame, in Neovim with each plugin, and in VS Code's editor: change a bold word, add a table row, fix a link, move a list item, and so on. I note keys, surprises and pictures. You do as many of them as you like, since the feel is yours to judge.

**3. Can Neovim be the judge?** Take a page, strip its marks, and type the same keys into Neovim on the plain text. What you then see on our page should read the same. If this holds for most commands, we have a judge that is not us. The commands where it fails are the list of things we must decide by hand.

The look has no such judge. For that we keep pictures of pages and compare them, as `ph view` does, and you say when one is right.

Spikes 1 and 2 can run side by side. Spike 3 needs the rules from spike 1.

## How we would know that the idea fails

- **You would rather use edamame or Neovim with a plugin** after a quarter of an hour with each. Then we stop, and perhaps help edamame with its Vim keys.
- **It feels slow.** The limit I propose is 16 ms from a key to a finished picture in our program, on a long page, in 95 of 100 keys.
- **The rules do not hold together.** If more than about ten commands need an exception of their own, Vim and the page do not fit, and the source should show on the current line as everyone else does it.
- **You lose your place** because the page jumps while you edit.

## Downloads that need your yes

| What | From | Size |
|---|---|---|
| edamame 0.1.9 for the Mac | its release page on GitHub | 7.3 MB |
| render-markdown.nvim | GitHub | 0.2 MB |
| markview.nvim | GitHub | 0.3 MB |

Neovim and VS Code are on your Mac. Spike 1 should need no download, since the packages that `ph view` uses are here already. The two plugins would run in a Neovim with a folder of its own, away from your settings.

edamame is a program by a stranger, so I will not run it in a pane of ph. If the security software on this Mac stopped it and took the terminal along, all your sessions would end.

## Questions for you

1. **Is it VS Code's own "Markdown Editor" that you have in mind,** or an extension, or Typora?
2. **Which of the three answers about the marks sounds right to you?** The trial has all of them. This only decides which one it starts with, and I would start with "only while you type".
3. **Is it fine if it works only in Ghostty and kitty?** That is the price of real type. I assume yes.
4. **Should `j` go down one line as you see it, or one line of the file as Vim does?** I propose as you see it, with `dd` still taking the whole paragraph.
5. **If edamame turned out to be nearly right, would you want us to stop,** or do you want your own either way?
6. **May I download the three things above, and where should edamame run?** I propose that you open it yourself in a plain Terminal window, outside of ph. I would prepare the page and the one line to paste.
