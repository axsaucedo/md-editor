# Spike 1: one page in your hand. It works on a copy, and changes nothing outside of this folder.
HERE := $(patsubst %/,%,$(dir $(abspath $(lastword $(MAKEFILE_LIST)))))
VIM := modal-editor-core
PAGE := $(HERE)/page.md

.PHONY: help build try
help:
	@echo "make try            open a copy of page.md"
	@echo "make try PAGE=FILE  open a copy of another file"
	@echo "make build          build it"

# Our Vim engine, as it was at this commit, with the settings that Neovim has for Markdown.
$(HERE)/tmp/engine/Cargo.toml: $(HERE)/engine.patch
	@rm -rf $(HERE)/tmp/engine && mkdir -p $(HERE)/tmp
	@git -C $(VIM) archive 65d9a42 engine | tar -x -C $(HERE)/tmp
	@patch -s -p1 -d $(HERE)/tmp/engine < $(HERE)/engine.patch

build: $(HERE)/tmp/engine/Cargo.toml
	@cargo build --release --offline --quiet --manifest-path $(HERE)/Cargo.toml

# Copies stand under tmp/try with their whole path, so that links between pages lead where they do in truth.
# What was tried before is kept, with its comments.
TRY := $(HERE)/tmp/try
try: build
	@[ ! -d $(TRY) ] || mv $(TRY) $(HERE)/tmp/tried-$(date +%m%d-%H%M%S)
	@mkdir -p $(dir $(TRY)$(abspath $(PAGE))) && cp $(abspath $(PAGE)) $(TRY)$(abspath $(PAGE))
	@[ ! -f $(basename $(abspath $(PAGE))).notes.txt ] || cp $(basename $(abspath $(PAGE))).notes.txt $(TRY)$(basename $(abspath $(PAGE))).notes.txt
	@TRY=$(TRY) $(HERE)/target/release/one-page $(TRY)$(abspath $(PAGE))
	@echo "Your copy is $(TRY)$(abspath $(PAGE))"
	@echo "Your comments are beside it, in $(notdir $(basename $(PAGE))).notes.txt"
