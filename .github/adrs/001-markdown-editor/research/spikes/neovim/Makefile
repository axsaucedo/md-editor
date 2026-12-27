# Spike 3: the same keys into Neovim and into the page of spike 1.
HERE := $(patsubst %/,%,$(dir $(abspath $(lastword $(MAKEFILE_LIST)))))
VIM := modal-editor-core

.PHONY: compare
# How our Vim engine's project asks Neovim, borrowed as it was at this commit.
compare: ## make compare A="RUNS SEED PAGE..."
	@mkdir -p $(HERE)/tmp && git -C $(VIM) archive 65d9a42 check/nvim.py check/options.vim | tar -x -C $(HERE)/tmp
	@python3 $(HERE)/compare.py $(A)
