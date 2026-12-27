# Proposed research, second version: the page of `ph view`, edited with Vim

## What I understood

**You see the page as `ph view` draws it, and you edit that same page. When the cursor comes onto something, its marks appear: on a link its `[...](...)`, on a code block its backticks. It stays styled, so a large title stays large while you edit it. The keys are Vim's, one to one.**

A link, first with the cursor elsewhere and then with the cursor on it:

````text
  Read the guide before you start.

  Read the [guide](https://example.com/guide) before you start.
            ^ cursor
````

A code block, first with the cursor elsewhere and then with the cursor in it:

````text
  | make test          |

  | ```sh              |
  | make test          |
  |  ^ cursor          |
  | ```                |
````

In normal mode you move over the page. With `i` you type into the styled text: letters, deleting, new lines.

It is a project of its own and not a part of `ph view`. edamame does not do this, since it has only one size of letters. The first version has headings, paragraphs, bold, italic, lists, links and code. It has no tables, diagrams or pictures.

## How VS Code's Markdown Editor does it

I read the program that is on your Mac, version 1.134. I have not run it.

- **The file's text is the truth.** Every edit changes that text, and the page is drawn from it again.
- **The marks appear for the whole paragraph the cursor is in,** and not only for the one link. In a list it is the one item. They are small and grey, and the text keeps its style.
- **Some things are done so that nothing jumps.** The `##` of a title appears in the left margin, so the title does not move. The lines with the backticks keep their room while they are hidden.
- **The cursor jumps over hidden marks,** and up and down go by the lines you see.

You wrote that the `[...](...)` appears when you are on the link. So I start with the link alone, and a key in the first trial switches to the whole paragraph, as VS Code has it. I would copy the margin and the kept room as they are.

## Vim, one to one

This fits better than I first thought. If the marks of a thing appear as soon as the cursor is on it, **the cursor never stands on something you cannot see.** So Vim can work on the text of the file with no rules of our own, and Neovim can judge every key.

In four places plain Vim may feel odd on a page:

- **`j` and `k` go by lines of the file.** A paragraph is often one long line there, so `j` jumps over all of it, however many rows you see. For the next row Vim has `gj` and `gk`. Our engine does not have these two yet.
- **`dd` takes the whole paragraph,** for the same reason.
- **`w` also stops at the marks,** at `[` and `**`, since to Vim they are text. They appear as you arrive.
- **One new line does not make a new paragraph in Markdown.** After `o` you type on a line of its own, but without an empty line between them the two flow together once you leave.

## What it is built on

You suggested `engine-2d`, and I had put it aside too quickly. Compared fairly:

| | A small drawer of its own, begun from a copy of `ph view`'s | `engine-2d` |
|---|---|---|
| Looks like `ph view` | Yes, it is the same drawing | To be built |
| Bold and links inside a wrapped paragraph | There | Missing: a text has one style, and only for a single line does it say where each letter stands |
| Movement and light, such as a cursor that glides | To be built | There |
| Keys, mouse and checking by picture | Partly there | There |
| From a key to the picture | Not measured. A whole long page takes 65 ms to lay out, so only the changed paragraph may be done again | 7 ms, measured in that project for its own scenes |
| Size and memory | 1.2 MB, about 55 MB | About 12 MB, 110 to 260 MB |

**I would start with the first,** since the hard part here is styled text that wraps, and only that one has it. The second spike tests whether this is right.

## The spikes

**1. One page in your hand.** You open it and edit it.
- **It has** a page with everything of the first version, drawn like `ph view`, with our Vim engine behind it. You move with `h j k l`, `w b`, `0 $`, `gg G` and `gj gk`. You edit with `i a o`, `x`, `dd`, `cw`, `u` and `.`. One key switches the marks between the link alone and the whole paragraph.
- **It answers** whether this is the thing you mean, and which of the two is better.
- **It ends the idea** if the text jumps so much when marks appear that you lose your place, in both ways of showing them.

**2. The same paragraph on `engine-2d`.** One wrapped paragraph with bold and a link, and a cursor to type with, beside the same one from spike 1.
- **It answers** which of the two we build on: how long from a key to the picture, how much memory, how it looks, and what `engine-2d` would have to learn first.
- **It ends `engine-2d` for this** if a key takes more than 16 ms in more than 5 of 100 cases, or if styled text has to be built around it and not in it. The same 16 ms holds for the other way.

**3. Is it really Vim?** The same keys go into Neovim and into ours, on real Markdown files.
- **It answers** three things after every key: is the text the same, is the cursor at the same place, and can you see what it stands on?
- **It ends "one to one"** if the page needs rules of its own after all. Then you get the list of them and decide.

Spike 1 comes first and alone, since your hand may change the other two. All of them work on copies in `tmp/`, and the four projects stay as they are. **Nothing has to be downloaded.**

## Still open

1. **Did I get the first paragraph right?** If not, correct that one before anything else.
2. **Is it fine if it works only in Ghostty and kitty, and in ph inside them?** Real type in a terminal needs pictures, and few terminals show them. I assume yes.
