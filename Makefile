# md-editor: make, make run FILE=..., make test. Nothing here is downloaded, and only make install writes outside of this folder.
HERE := $(patsubst %/,%,$(dir $(abspath $(lastword $(MAKEFILE_LIST)))))
VIM := rustvim
VIM_AT := f7a7897
MERMAID := micro-mermaid
MERMAID_AT := 6c1dd1e
BIN := $(HERE)/target/release/md-editor
PAGE := $(HERE)/sample/page.md
TRY := $(HERE)/tmp/try

.PHONY: help build run try try-read test neovim speed install clean
help:
	@echo "make run FILE=page.md    edit a file"
	@echo "make try                 try it on a copy of a sample, PAGE=page.md for a copy of another one"
	@echo "make try-read            the same, opened to read and comment: i edits, Escape goes back"
	@echo "make build               target/release/md-editor"
	@echo "make test                all checks, about four minutes"
	@echo "make neovim              the same keys into Neovim and into this, A='RUNS SEED PAGE...'"
	@echo "make speed               from a key to the finished screen"
	@echo "make install             put md-editor into ~/.local/bin"

# Our Vim engine as it was at this commit, with what Markdown needs, until it has that itself.
$(HERE)/tmp/engine/Cargo.toml: $(HERE)/engine.patch $(HERE)/Makefile
	@rm -rf $(HERE)/tmp/engine && mkdir -p $(HERE)/tmp
	@git -C $(VIM) archive $(VIM_AT) engine | tar -x -C $(HERE)/tmp
	@patch -s -p1 -d $(HERE)/tmp/engine < $(HERE)/engine.patch

# Our engine for diagrams, as it was at this commit.
$(HERE)/tmp/micro-mermaid/Cargo.toml: $(HERE)/Makefile
	@rm -rf $(HERE)/tmp/micro-mermaid && mkdir -p $(HERE)/tmp
	@git -C $(MERMAID) archive --prefix=micro-mermaid/ $(MERMAID_AT) | tar -x -m -C $(HERE)/tmp

build: $(HERE)/tmp/engine/Cargo.toml $(HERE)/tmp/micro-mermaid/Cargo.toml
	@cargo build --release --offline --quiet --manifest-path $(HERE)/Cargo.toml

run: build
	@$(BIN) "$(FILE)"

# Copies stand under tmp/try with their whole path, so that links between pages lead where they do in truth.
# What was tried before is kept, and its comments come along.
try: build
	@[ ! -d $(TRY) ] || mv $(TRY) $(HERE)/tmp/tried-$$(date +%m%d-%H%M%S)
	@mkdir -p $(dir $(TRY)$(abspath $(PAGE))) && cp $(abspath $(PAGE)) $(TRY)$(abspath $(PAGE))
	@[ ! -f $(basename $(abspath $(PAGE))).notes.txt ] || cp $(basename $(abspath $(PAGE))).notes.txt $(TRY)$(basename $(abspath $(PAGE))).notes.txt
	@old=$$(ls -d $(HERE)/tmp/tried-* 2>/dev/null | tail -1); n="$$old$(basename $(abspath $(PAGE))).notes.txt"; [ ! -f "$$n" ] || cp "$$n" $(TRY)$(basename $(abspath $(PAGE))).notes.txt
	@TRY=$(TRY) $(BIN) $(HOW) $(TRY)$(abspath $(PAGE))
	@echo "Your copy is $(TRY)$(abspath $(PAGE))"
	@n=$(TRY)$(basename $(abspath $(PAGE))).notes.txt; [ -f $$n ] && echo "Your comments are $$n" || echo "You left no comments on it"

try-read:
	@$(MAKE) --no-print-directory -f $(HERE)/Makefile try HOW=-R PAGE=$(if $(filter file,$(origin PAGE)),$(HERE)/.github/adrs/001-markdown-editor/research/ph-view-and-the-editor.md,$(PAGE))

test: build
	@cargo test --release --offline --quiet --manifest-path $(HERE)/Cargo.toml -- --nocapture
	@python3 $(HERE)/tests/lists.py
	@python3 $(HERE)/tests/comments.py
	@python3 $(HERE)/tests/terminal.py
	@python3 $(HERE)/tests/locked.py
	@python3 $(HERE)/tests/reader.py
	@python3 $(HERE)/tests/in_ph.py
	@python3 $(HERE)/tests/look.py
	@python3 $(HERE)/tests/pictures.py
	@python3 $(HERE)/tests/round_3.py
	@python3 $(HERE)/tests/round_4.py
	@python3 $(HERE)/tests/closes.py
	@python3 $(HERE)/tests/tables.py
	@python3 $(HERE)/tests/safety.py
	@python3 $(HERE)/tests/random_keys.py 60 1
	@python3 $(HERE)/tests/round_trip.py $(HERE)

# How the engine's project asks Neovim, borrowed as it was at that commit.
neovim: build
	@git -C $(VIM) archive $(VIM_AT) check/nvim.py check/options.vim | tar -x -C $(HERE)/tmp
	@python3 $(HERE)/tests/neovim.py $(A)

speed: build
	@python3 $(HERE)/tests/speed.py

install: build
	@mkdir -p $(HOME)/.local/bin && install $(BIN) $(HOME)/.local/bin/md-editor
	@echo "md-editor is in ~/.local/bin"

clean:
	@rm -rf $(HERE)/target $(HERE)/tmp/engine $(HERE)/tmp/check
