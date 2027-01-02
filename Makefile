# phantom-markdown: make setup once, then make run FILE=..., make test. Only make setup downloads, and only make install writes outside of this folder.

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
# The real Python, looked up once: python3 can be a script that looks for the version at each start.
ifndef PY
PY := $(shell python3 -c 'import sys; print(sys.executable)')
endif
export PY
BIN := $(HERE)/target/release/phantom-markdown
PAGE := $(HERE)/sample/page.md
override TRY := $(HERE)/tmp/try

.PHONY: help setup build run try try-read quick test test-all rust lint neovim speed slower skia film install clean
help:
	@echo "make setup               once: fetch our two engines and the crates"
	@echo "make run FILE=page.md    edit a file"
	@echo "make try                 try it on a copy of a sample, PAGE=page.md for a copy of another one"
	@echo "make try-read            the same, opened to read and comment: i edits, Escape goes back"
	@echo "make build               target/release/phantom-markdown"
	@echo "make quick               after each change: what needs no terminal, in seconds. ONLY='tables front' takes some"
	@echo "make test                all checks but those against Neovim and the clock, some minutes"
	@echo "make test-all            every check there is, to the end whatever fails, and how many passed. JOBS=4"
	@echo "make lint                clippy and ruff, no warning allowed"
	@echo "make neovim              the same keys into Neovim and into this, A='RUNS SEED PAGE...'"
	@echo "make speed               from a key to the finished screen"
	@echo "make slower OLD= NEW=    whether a commit is slower than another, 8 times each, on a Mac with nothing else to do"
	@echo "make skia                the trial: the same pages by Core Text and by Skia, their letters, pictures, size, memory and time"
	@echo "make film                draw the film of the README anew, without a terminal. It needs Pillow"
	@echo "make install             put phantom-markdown into ~/.local/bin"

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
	@[ -n "$(FILE)" ] || { echo "make run needs a file: make run FILE=page.md. make try opens a sample"; exit 2; }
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
# Each file of tests/ is one, also a new one. pane is what they share, quick runs others of them, and neovim and speed stand below.
TESTS := $(filter-out pane quick neovim speed slower by_skia on_linux,$(basename $(notdir $(wildcard $(HERE)/tests/*.py))))
random_keys: ARGS := 60 1
round_trip: ARGS := "$(HERE)"

# It fetches Skia, as rust-skia has built it. On GitHub the run hands over what lies in ~/said.
skia: build
	@mkdir -p "$(HERE)/tmp/by_skia" && cp "$(BIN)" "$(HERE)/tmp/by_skia/without"
	@cargo build --release --locked --quiet --features skia --manifest-path "$(HERE)/Cargo.toml" && cp "$(BIN)" "$(HERE)/tmp/by_skia/with"
	@code=0; cargo test --release --locked --quiet --features skia --lib --manifest-path "$(HERE)/Cargo.toml" -- --nocapture --test-threads=1 --include-ignored skia::tests:: || code=1; \
	"$(PY)" "$(HERE)/tests/by_skia.py" "$(HERE)/tmp/by_skia/with" "$(HERE)/tmp/by_skia/without" || code=1; \
	[ ! -d ~/said ] || cp "$(HERE)"/tmp/by_skia/*.png ~/said/; exit $$code

# After each change, in seconds. It leaves out what needs a terminal or the optimised program, so make test stands before a merge.
quick: $(HERE)/tmp/engine/Cargo.toml $(HERE)/tmp/micro-mermaid/Cargo.toml
	@cargo build --offline --quiet --manifest-path "$(HERE)/Cargo.toml"
	@"$(PY)" "$(HERE)/tests/quick.py" $(ONLY)

rust: build
	@cargo test --release --offline --quiet --no-fail-fast --manifest-path "$(HERE)/Cargo.toml" -- --nocapture --include-ignored

test: rust
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" -k -j5 $(TESTS)

$(TESTS):
	@"$(PY)" "$(HERE)/tests/$@.py" $(ARGS)

# Every check there is. Left out: film, which draws for a person to look at, and the spikes in .github/adrs, which are research.
# quick is the same scripts with the build that looks for overflows. It takes their folders in tmp, so it runs after them, and
# speed goes by the clock, which other work on the same Mac turns red, so it is no part: make slower compares 2 commits on one of GitHub's.
PARTS := rust neovim $(TESTS)
ALONE := quick
JOBS ?= 4
# override: test-all removes it, so nobody else says which folder it is.
override ALL := $(HERE)/tmp/test-all
has = git -C "$(1)" cat-file -e "$(2)^{commit}" 2>/dev/null || { echo "missing: $(3) at $(2), which only make setup fetches, or name a folder that has it with $(4)=FOLDER"; exit 1; }
test-all:
	@$(call has,$(VIM),$(VIM_AT),rustvim,VIM)
	@$(call has,$(MERMAID),$(MERMAID_AT),micro-mermaid,MERMAID)
	@command -v ph >/dev/null || { echo "missing: ph, which tests/in_ph.py plays in"; exit 1; }
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" build
	@rm -rf "$(ALL)" && mkdir -p "$(ALL)"
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" -j$(JOBS) $(PARTS:%=all/%)
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" -j1 $(ALONE:%=all/%)
	@worst=0; ok=0; red=0; none=0; for p in $(PARTS) $(ALONE); do \
	  if ! test -s "$(ALL)/$$p"; then none=$$((none + 1)); test $$worst -gt 0 || worst=1; continue; fi; \
	  read c < "$(ALL)/$$p"; if test $$c = 0; then ok=$$((ok + 1)); else red=$$((red + 1)); test $$worst -ge $$c || worst=$$c; fi; \
	done; echo "test-all: $$ok parts passed, $$red failed, $$none didn't run. What each said is in tmp/test-all/. Time is judged by make slower"; exit $$worst

# One part: all it says in a file, its last line on the screen, and more of it when it is red. One that says nothing but what cargo says of the build has checked nothing, so it is red too.
all/%:
	@$(MAKE) --no-print-directory -f "$(HERE)/Makefile" $* > "$(ALL)/$*.txt" 2>&1; c=$$?; \
	  test $$c != 0 || grep -vE "^ *(Compiling|Finished|Blocking) " "$(ALL)/$*.txt" | grep -q . || { echo "it said nothing" > "$(ALL)/$*.txt"; c=1; }; echo $$c > "$(ALL)/$*"; \
	  if test $$c = 0; then printf '%-12s passed  ' $*; tail -1 "$(ALL)/$*.txt"; else printf '%-12s FAILED, exit %s\n' $* $$c; tail -25 "$(ALL)/$*.txt"; fi

# Without cargo fmt --check: the code is laid out by hand, and rustfmt would change it in 516 places.
lint: build
	@cargo clippy --release --offline --quiet --all-targets --manifest-path "$(HERE)/Cargo.toml" -- -D warnings
	@command -v ruff >/dev/null || { echo "missing: ruff, which reads the Python"; exit 1; }
	@ruff check --quiet --no-cache --select F,E9 "$(HERE)/tests" "$(HERE)/docs"
	@echo "lint: all good"

# How the engine's project asks Neovim, borrowed as it was at that commit.
neovim: build
	@$(call fetched,$(VIM),$(VIM_FROM),$(VIM_AT),rustvim)
	@git -C "$(VIM)" archive $(VIM_AT) check/nvim.py check/options.vim | tar -x -C "$(HERE)/tmp"
	@"$(PY)" "$(HERE)/tests/neovim.py" $(A)

speed: build
	@"$(PY)" "$(HERE)/tests/speed.py"

# Whether NEW is slower than OLD, each built in a folder of its own and played 8 times in turns: make slower OLD=origin/main NEW=HEAD
# Both are measured by the speed.py that stands here, so OLD may be any commit.
slower:
	@"$(PY)" "$(HERE)/tests/slower.py" "$(OLD)" "$(NEW)" 'make setup build >/dev/null 2>&1 && PHANTOM_MARKDOWN="$$PWD/target/release/phantom-markdown" "$(PY)" "$(HERE)/tests/speed.py"'

film: build
	@"$(PY)" "$(HERE)/docs/film.py"

install: build
	@mkdir -p "$(HOME)/.local/bin" && install "$(BIN)" "$(HOME)/.local/bin/phantom-markdown"
	@echo "phantom-markdown is in ~/.local/bin"

clean:
	@rm -rf "$(HERE)/target" "$(HERE)/tmp/engine" "$(HERE)/tmp/check" "$(HERE)/tmp/film"
