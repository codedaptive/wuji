#!/bin/sh
set -u
here=$(cd "$(dirname "$0")" && pwd)
makefile="$here/../Makefile"
fails=0

work=$(mktemp -d "${TMPDIR:-/tmp}/clean_tests.XXXXXX")
checkout="$work/checkout"
outside="$work/outside-target"
record="$work/recorded"
stub="$work/cargo-stub.sh"
mkdir -p "$checkout" "$outside"
checkout=$(cd "$checkout" && pwd -P)
echo keep > "$outside/marker"

cat > "$stub" <<'EOF'
#!/bin/sh
printf '%s' "${CARGO_TARGET_DIR-unset}" > "$CLEAN_TESTS_RECORD"
[ "$1" = clean ] && [ -n "${CARGO_TARGET_DIR-}" ] && rm -r -f "$CARGO_TARGET_DIR"
exit 0
EOF
chmod +x "$stub"

CARGO_TARGET_DIR="$outside" CLEAN_TESTS_RECORD="$record" ${MAKE:-make} --no-print-directory -s -C "$checkout" -f "$makefile" clean CARGO="$stub" >/dev/null 2>&1
rc=$?

check() {
    if [ "$2" = "$3" ]; then echo "ok    $1"
    else echo "FAIL  $1: got $2 (want $3)"; fails=$((fails + 1)); fi
}

check "clean exits 0" "$rc" 0
check "clean gives cargo the checkout-local target folder" "$(cat "$record" 2>/dev/null)" "$checkout/cargo-target"
check "the inherited target folder's marker survives" "$(cat "$outside/marker" 2>/dev/null)" keep

[ "$fails" = 0 ] && echo "clean_tests: all passed" || { echo "clean_tests: $fails failed"; exit 1; }
