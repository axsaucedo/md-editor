# md-editor: make setup once, then make run FILE=..., make test. Only make setup downloads, and only make install writes outside of this folder.

# make takes a path with a blank in it for two, and rules below remove folders by their whole path. So it ends here, before any of them.
$(if $(filter 1,$(words $(abspath $(MAKEFILE_LIST)))),,$(error make cannot work here: the path to this folder has a blank in it. Please move it to a path without one))

# override: nobody else says which folder this is, since rules below remove what is in it.
override HERE := $(patsubst %/,%,$(dir $(abspath $(lastword $(MAKEFILE_LIST)))))
# It ends for the signs too that end the quotes around a path, or that the shell reads inside of them.
$(if $(findstring ",$(HERE))$(findstring ',$(HERE))$(findstring `,$(HERE))$(findstring $$,$(HERE))$(findstring \,$(HERE)),$(error make cannot work here: the path to this folder has a quote, a backtick, a dollar or a backslash in it))
VIM_FROM := https://github.com/axsaucedo/rustvim.git
VIM_AT := 65793cb2e2f39382825e16088dacf1fd620ca114
VIM := $(HERE)/tmp/from/rustvim-$(VIM_AT)
MERMAID_FROM := https://github.com/axsaucedo/micro-mermaid.git
MERMAID_AT := 7bfcb05f73c7ce64f98dc1adfd0adbc8c72d06e0
MERMAID := $(HERE)/tmp/from/micro-mermaid-$(MERMAID_AT)
BIN := $(HERE)/target/release/md-editor
PAGE := $(HERE)/sample/page.md
override TRY := $(HERE)/tmp/try

.PHONY: help setup build run try try-read quick test lint neovim speed film install clean
help:
	@echo "make setup               once: fetch our two engines and the crates"
	@echo "make run FILE=page.md    edit a file"
	@echo "make try                 try it on a copy of a sample, PAGE=page.md for a copy of another one"
	@echo "make try-read            the same, opened to read and comment: i edits, Escape goes back"
	@echo "make build               target/release/md-editor"
	@echo "make quick               after each change: what needs no terminal, in seconds. ONLY='tables front' takes some"
	@echo "make test                all checks, some minutes"
	@echo "make lint                clippy, no warning allowed"
	@echo "make neovim              the same keys into Neovim and into this, A='RUNS SEED PAGE...'"
	@echo "make speed               from a key to the finished screen"
	@echo "make film                draw the film of the README anew, without a terminal. It needs Pillow"
	@echo "make install             put md-editor into ~/.local/bin"

# Only the one commit of each, in a folder with its name, so that a clone from before fetches the next one. Whoever has the
# repositories already names them: make VIM=... MERMAID=... Such a folder is only read, and never made, filled or removed here.
fetched = git -C "$(1)" cat-file -e "$(3)^{commit}" 2>/dev/null || { \
	[ "$(1)" = "$(HERE)/tmp/from/$(4)-$(3)" ] || { echo "$(1) is no repository with the commit $(3)"; exit 1; }; \
	echo "fetching $(2)"; mkdir -p "$(HERE)/tmp/from" && new=$$(mktemp -d "$(HERE)/tmp/from/new-XXXXXX") && git init -q "$$new" \
	&& git -C "$$new" fetch -q --depth 1 "$(2)" "$(3)" && git -C "$$new" update-ref HEAD FETCH_HEAD && mv "$$new" "$(1)"; }
setup: $(HERE)/tmp/engine/Cargo.toml $(HERE)/tmp/micro-mermaid/Cargo.toml
	@cargo fetch --locked --manifest-path "$(HERE)/Cargo.toml"

# Our Vim engine as it was at this commit.
$(HERE)/tmp/engine/Cargo.toml: $(HERE)/Makefile
	@$(call fetched,$(VIM),$(VIM_FROM),$(VIM_AT),rustvim)
	@rm -rf "$(HERE)/tmp/engine" && mkdir -p "$(HERE)/tmp"
	@git -C "$(VIM)" archive $(VIM_AT) engine | tar -x -m -C "$(HERE)/tmp"

# Our engine for diagrams, as it was at this commit.
$(HERE)/tmp/micro-mermaid/Cargo.toml: $(HERE)/Makefile
	@$(call fetched,$(MERMAID),$(MERMAID_FROM),$(MERMAID_AT),micro-mermaid)
	@rm -rf "$(HERE)/tmp/micro-mermaid" && mkdir -p "$(HERE)/tmp"
	@git -C "$(MERMAID)" archive --prefix=micro-mermaid/ $(MERMAID_AT) | tar -x -m -C "$(HERE)/tmp"

build: $(HERE)/tmp/engine/Cargo.toml $(HERE)/tmp/micro-mermaid/Cargo.toml
	@cargo build --release --offline --quiet --manifest-path "$(HERE)/Cargo.toml"

run: build
	@"$(BIN)" "$(FILE)"

# Copies stand under tmp/try with their whole path, so that links between pages lead where they do in truth.
# What was tried before is kept, and its comments come along.
try: build
	@[ ! -d "$(TRY)" ] || mv "$(TRY)" "$(HERE)/tmp/tried-$$(date +%m%d-%H%M%S)"
	@mkdir -p "$(dir $(TRY)$(abspath $(PAGE)))" && cp "$(abspath $(PAGE))" "$(TRY)$(abspath $(PAGE))"
	@[ ! -f "$(basename $(abspath $(PAGE))).notes.txt" ] || cp "$(basename $(abspath $(PAGE))).notes.txt" "$(TRY)$(basename $(abspath $(PAGE))).notes.txt"
	@old=$$(ls -d "$(HERE)"/tmp/tried-* 2>/dev/null | tail -1); n="$$old$(basename $(abspath $(PAGE))).notes.txt"; [ ! -f "$$n" ] || cp "$$n" "$(TRY)$(basename $(abspath $(PAGE))).notes.txt"
	@TRY="$(TRY)" "$(BIN)" $(HOW) "$(TRY)$(abspath $(PAGE))"
	@echo "Your copy is $(TRY)$(abspath $(PAGE))"
	@n="$(TRY)$(basename $(abspath $(PAGE))).notes.txt"; [ -f "$$n" ] && echo "Your comments are $$n" || echo "You left no comments on it"

try-read:
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" try HOW=-R PAGE="$(PAGE)"

# Beside each other, since most of their time is waiting for a terminal.
TESTS := lists comments terminal locked reader in_ph look pictures round_3 round_4 round_5 modes words links copy whole front hidden down run_a_block glide closes tables safety random_keys round_trip
random_keys: ARGS := 60 1
round_trip: ARGS := "$(HERE)"

# After each change, in seconds. It leaves out what needs a terminal or the optimised program, so make test stands before a merge.
quick: $(HERE)/tmp/engine/Cargo.toml $(HERE)/tmp/micro-mermaid/Cargo.toml
	@cargo build --offline --quiet --manifest-path "$(HERE)/Cargo.toml"
	@python3 "$(HERE)/tests/quick.py" $(ONLY)

test: build
	@cargo test --release --offline --quiet --manifest-path "$(HERE)/Cargo.toml" -- --nocapture
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" -k -j5 $(TESTS)

$(TESTS):
	@python3 "$(HERE)/tests/$@.py" $(ARGS)

lint: build
	@cargo clippy --release --offline --quiet --all-targets --manifest-path "$(HERE)/Cargo.toml" -- -D warnings
	@echo "lint: all good"

# How the engine's project asks Neovim, borrowed as it was at that commit.
neovim: build
	@$(call fetched,$(VIM),$(VIM_FROM),$(VIM_AT),rustvim)
	@git -C "$(VIM)" archive $(VIM_AT) check/nvim.py check/options.vim | tar -x -C "$(HERE)/tmp"
	@python3 "$(HERE)/tests/neovim.py" $(A)

speed: build
	@python3 "$(HERE)/tests/speed.py"

film: build
	@python3 "$(HERE)/docs/film.py"

install: build
	@mkdir -p "$(HOME)/.local/bin" && install "$(BIN)" "$(HOME)/.local/bin/md-editor"
	@echo "md-editor is in ~/.local/bin"

clean:
	@rm -rf "$(HERE)/target" "$(HERE)/tmp/engine" "$(HERE)/tmp/check" "$(HERE)/tmp/film"
