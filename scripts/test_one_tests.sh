#!/bin/sh
# test_one_tests.sh: checks test_one.sh's path handling. Each case runs test_one.sh with CARGO=echo, so cargo is
# never called and no test runs, and compares its whole output (bar trailing newlines) and exit code with what they
# must be.
# Run from the repository root (make script-test).
set -u
here=$(dirname "$0")
fails=0

# check NAME DIR GROUP EXIT OUTPUT: test_one.sh exits EXIT and prints exactly OUTPUT, bar trailing newlines.
# CARGO_TEST_ARGS is cleared, since test_one.sh reads it and a value left in the environment would change the command
# it prints.
check() {
    out=$(CARGO_TEST_ARGS= CARGO=echo sh "$here/test_one.sh" "$2" "$3" 2>&1); rc=$?
    if [ "$rc" = "$4" ] && [ "$out" = "$5" ]; then echo "ok    $1"
    else echo "FAIL  $1: exit $rc (want $4), output: $out (want: $5)"; fails=$((fails + 1)); fi
}

module_refusal="test-one: a module path with a segment ending in integration has no unit tests here; use DIR=crates/cli GROUP=integration"
target_refusal="test-one: DIR must name a test target, not a file inside one; use DIR=crates/cli/tests/across_kits"

check "a module named integration refuses" crates/cli/src/install/integration unit 2 "$module_refusal"
check "a module ending in integration refuses" crates/cli/src/foo_integration unit 2 "$module_refusal"
check "a module under one ending in integration refuses" crates/cli/src/x_integration/y unit 2 "$module_refusal"
check "a module starting with integration runs" crates/folders/src/integration_folder unit 0 "test -p folders --lib integration_folder:: -- --skip integration::"
check "a plain module runs" crates/cli/src/install unit 0 "test -p cli --lib install:: -- --skip integration::"
check "a source file runs its module without .rs" crates/cli/src/help/program_help_lines_tests.rs unit 0 "test -p cli --lib help::program_help_lines_tests:: -- --skip integration::"
check "a second source file runs its module without .rs" crates/cli/src/help/help_report_tests.rs unit 0 "test -p cli --lib help::help_report_tests:: -- --skip integration::"
check "a source file ending in integration refuses" crates/cli/src/x/foo_integration.rs unit 2 "$module_refusal"
check "a module with .rs inside its name keeps it" crates/cli/src/a.rsx unit 0 "test -p cli --lib a.rsx:: -- --skip integration::"
check "a target's main.rs runs the target" crates/cli/tests/across_kits/main.rs integration 0 "test -p cli --test across_kits"
check "a double slash before a target's main.rs runs the target" crates/cli/tests//across_kits/main.rs integration 0 "test -p cli --test across_kits"
check "a single-file target runs" crates/cli/tests/help_runs.rs integration 0 "test -p cli --test help_runs"
check "a non-main file inside a target refuses" crates/cli/tests/across_kits/guard_hooks.rs integration 2 "$target_refusal"
check "a main.rs nested deeper inside a target refuses" crates/cli/tests/across_kits/sub/main.rs integration 2 "$target_refusal"
check "the validation target's main.rs runs in release" crates/cli/tests/validation/main.rs integration 0 "test -p cli --release --test validation"
check "a double and trailing slash runs the target" crates/cli/tests//across_kits/ integration 0 "test -p cli --test across_kits"
check "a plain target runs" crates/cli/tests/across_kits integration 0 "test -p cli --test across_kits"

work=$(mktemp -d "${TMPDIR:-/tmp}/test_one_tests.XXXXXX")
demo="$work/crates/demo"
mkdir -p "$demo/src/x/integration" "$demo/tests/across" "$demo/tests/solo" "$demo/tests/validation"
ln -s "$(cd "$here" && pwd)" "$work/scripts"
for f in src/lib.rs src/x/integration/own.rs tests/across/main.rs tests/across/guard_hooks.rs; do
    echo '// codechi:test zit' > "$demo/$f"
done
for f in src/gap_tests.rs src/x/integration/covered.rs tests/across/landed.rs tests/across/hooks.rs \
    tests/solo/main.rs tests/validation/main.rs; do
    echo '// codechi:test rit' > "$demo/$f"
done

class_check() {
    out=$(MAKEFILES= CARGO_TEST_ARGS= ${MAKE:-make} -s --no-print-directory -C "$work" -f "$here/../Makefile" test-one \
        DIR=crates/demo GROUP="$3" CLASS="$2" CARGO=echo 2>&1); rc=$?
    if [ "$rc" = 0 ] && [ "$out" = "$4" ]; then echo "ok    $1"
    else echo "FAIL  $1: exit $rc, output: $out (want: $4)"; fails=$((fails + 1)); fi
}

class_check "a landing-covered rit file is skipped in a zone integration run" post integration \
"test -p demo --lib -- integration:: --skip x::integration::covered::
test -p demo --test across -- --skip landed::"
class_check "a GAP rit file still runs in the zone's unit run" post unit "test -p demo --lib -- --skip integration::"
class_check "the landing run's selection is identical to before" land integration \
"test -p demo --lib -- integration::
test -p demo --test across --test solo"
class_check "a run with no CLASS keeps the landing run's selection" "" integration \
"test -p demo --lib -- integration::
test -p demo --test across --test solo"
rm -r -f "$work"

[ "$fails" = 0 ] && echo "test_one_tests: all passed" || { echo "test_one_tests: $fails failed"; exit 1; }
