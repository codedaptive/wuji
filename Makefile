# Wuji workspace targets: test-one, test-group, check, check-cross, test, accept, script-test, clean and tingclean. A make
# file named in MAKEFILES may add its own targets beside them.
CARGO ?= cargo
# Every test runs git against throwaway repositories only, so no developer's or machine's git config or system
# attributes file reaches it (a global core.hooksPath or commit.gpgsign, or a system merge rule, would change what
# the tests see). Set for every target and inherited by the git ccvcslib starts, which keeps these three (Wuji step
# 2: gitio has no per-call environment to set them).
export GIT_CONFIG_GLOBAL := /dev/null
export GIT_CONFIG_NOSYSTEM := 1
export GIT_ATTR_NOSYSTEM := 1
# Nor does the identity of whoever runs make: git prefers these variables to the throwaway repository's own config.
unexport GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
.PHONY: test-one test-group check check-cross test accept script-test clean tingclean

# Three test groups: GROUP=unit (default), integration or validation; scripts/test_one.sh says what each runs.
GROUP ?= unit
test-one:
	@CARGO="$(CARGO)" CARGO_TEST_ARGS="$(CARGO_TEST_ARGS)" CLASS="$(CLASS)" sh "$(CURDIR)/scripts/test_one.sh" "$(DIR)" "$(GROUP)"

test-group:
	@rc=0; for d in crates/*/; do [ -f "$$d/Cargo.toml" ] || continue; \
	  CARGO="$(CARGO)" CLASS="$(CLASS)" sh "$(CURDIR)/scripts/test_one.sh" "$${d%/}" "$(GROUP)" || rc=1; \
	done; exit $$rc

check:
	$(CARGO) check --workspace --all-targets

# The type-check for Linux and Windows from this Mac: it finds a compile error for either platform in seconds; no run
# is made on either (SPEC-platforms). Each target's standard library must be installed (rustup target add).
CROSS_TARGETS ?= x86_64-unknown-linux-gnu x86_64-pc-windows-msvc
check-cross:
	@rc=0; for t in $(CROSS_TARGETS); do $(CARGO) check --workspace --all-targets --target $$t || rc=1; done; exit $$rc

script-test:
	@sh "$(CURDIR)/scripts/test_one_tests.sh"
	@sh "$(CURDIR)/scripts/clean_tests.sh"
	@sh "$(CURDIR)/scripts/ting_clean_tests.sh"

clean:
	CARGO_TARGET_DIR="$(CURDIR)/cargo-target" $(CARGO) clean

tingclean:
	@if [ -z "$(DIR)" ]; then echo "usage: make tingclean DIR=<finished request folder>"; exit 2; fi; sh "$(CURDIR)/scripts/ting_clean.sh" "$(DIR)"

test:
	@$(MAKE) --no-print-directory test-group GROUP=$(GROUP)

# The acceptance drive, on throwaway repositories: builds the cli package's binary (ccwuji), runs
# the cli package's ignored tests in the test target accept (crates/cli/tests/accept) one at a time, and prints the
# report found at $(ACCEPT_REPORT). ACCEPT_AGENT, ACCEPT_MOOT_COPY and ACCEPT_TEAMS pass through from the environment
# for the drive to read; a step whose variable is unset is reported as not run. ACCEPT_TEAMS is the folder of team
# manifests the disk step reads the registered repositories from: no default, and with ACCEPT_MOOT_COPY set and
# ACCEPT_TEAMS unset the disk step fails. Exits with cargo test's status. No Windows or Linux run is made
# (SPEC-platforms).
ACCEPT_REPORT ?= $(CURDIR)/target/accept/report.txt
accept:
	$(CARGO) build -p cli --bins
	@mkdir -p "$(dir $(ACCEPT_REPORT))"; rm -f "$(ACCEPT_REPORT)"
	@rc=0; ACCEPT_REPORT="$(ACCEPT_REPORT)" $(CARGO) test -p cli --test accept -- --ignored --test-threads=1 || rc=$$?; \
	  if [ -f "$(ACCEPT_REPORT)" ]; then cat "$(ACCEPT_REPORT)"; else echo "accept: no report at $(ACCEPT_REPORT)"; fi; \
	  exit $$rc

ifeq ($(GROUP),unit)
ZONE_TEST = $(CARGO) test --workspace --lib -- --skip integration::
else
ZONE_TEST = $(MAKE) --no-print-directory test-group GROUP=$(GROUP)
endif
