SPIKE := $(dir $(abspath $(lastword $(MAKEFILE_LIST)))).github/adrs/001-markdown-editor/research/spikes/one-page

.PHONY: help try
help:
	@echo "make try            open spike 1 on a copy of a real page"
	@echo "make try PAGE=FILE  open it on a copy of another file, with its whole path"

try:
	@$(MAKE) --no-print-directory -C $(SPIKE) try
