#!/bin/sh
# test_one.sh DIR GROUP: the tests of one crate, source module or test target in one of the three test
# groups.
#   unit         the library's tests (--lib), minus any `integration` module inside them. The default.
#   integration  the library's `integration::` modules, then every test target in tests/ except `validation`.
#   validation   the crate's `validation` test target (tests/validation/main.rs), in release.
# DIR=crates/<crate>/src/<a>/<b> gives libtest the name filter a::b::, matched as a substring (unit only: the
# module run skips `integration::`, so run a module's `integration::` tests with DIR=crates/<crate>
# GROUP=integration).
# DIR=crates/<crate>/tests runs the integration targets (GROUP=validation: the validation target);
# DIR=crates/<crate>/tests/<target> runs that target, and tests/validation runs in release like GROUP=validation.
# CARGO (default cargo) and CARGO_TEST_ARGS come from the environment. A bare CARGO_TEST_ARGS name replaces a module's
# filter; dash arguments are appended. Arguments after a `--` in CARGO_TEST_ARGS reach libtest beside the group filter.
set -u
dir=${1:-}
group=${2:-unit}
cargo=${CARGO:-cargo}
args=${CARGO_TEST_ARGS:-}

case "$group" in unit|integration|validation) ;; *) echo "test-one: GROUP must be unit, integration or validation"; exit 2 ;; esac
case "$dir" in crates/?*) ;; "") echo "test-one: set DIR"; exit 2 ;; *) echo "test-one: DIR must start with crates/"; exit 2 ;; esac

d=$(printf '%s\n' "$dir" | sed 's|//*|/|g'); d=${d%/}; p=${d#crates/}; p=${p%%/*}; rest=${d#crates/$p}; root=crates/$p

# libtest arguments go after one `--`: reuse the caller's when CARGO_TEST_ARGS has one.
case " $args " in *" -- "*) sep="" ;; *) sep="--" ;; esac

# The test targets cargo discovers in tests/: each tests/<t>.rs and tests/<t>/main.rs, minus validation.
integration_targets() {
    for f in "$root"/tests/*.rs "$root"/tests/*/main.rs; do
        [ -f "$f" ] || continue
        case "$f" in */main.rs) t=${f%/main.rs}; t=${t##*/} ;; *) t=${f##*/}; t=${t%.rs} ;; esac
        [ "$t" = validation ] || printf ' --test %s' "$t"
    done
}

has_lib() { [ -f "$root/src/lib.rs" ]; }

run_unit() {
    has_lib || { echo "test-one: $p has no library, so no unit tests"; return 0; }
    $cargo test -p "$p" --lib $args $sep --skip integration::
}

run_integration() {
    [ "${CLASS:-}" != post ] || { run_zone_integration; return; }
    rc=0
    if has_lib; then $cargo test -p "$p" --lib $args $sep integration:: || rc=1; fi
    targets=$(integration_targets)
    if [ -n "$targets" ]; then $cargo test -p "$p" $targets $args || rc=1; fi
    return $rc
}

rit_scan() {
    { grep -rlx --include='*.rs' -- '// codechi:test rit' "$1" 2>/dev/null | sed 's/^/R /'
      find "$1" -name '*.rs' -type f | sed 's/^/A /'; } |
    awk -v base="$1/" -v lib="$2" -v targets="$3" '
        BEGIN { n = split(targets, ts, " "); for (i = 1; i <= n; i++) if (ts[i] != "--test") tgt[ts[i]] = 1 }
        { f = substr($0, length(base) + 3); sub(/\.rs$/, "", f); t = "" }
        !lib { t = f; sub(/\/.*/, "", t); if (!(t in tgt)) next; f = (f == t) ? "" : substr(f, length(t) + 2) }
        { if (f ~ /^(lib|main|mod)$/) f = ""; else sub(/\/mod$/, "", f); gsub(/\//, "::", f) }
        $1 == "R" { r[t SUBSEP f] = 1; next }
        { a[t SUBSEP f] = 1 }
        END {
            for (k in a) if (!(k in r)) { split(k, kp, SUBSEP); mixed[kp[1]] = 1 }
            for (i = 1; i <= n; i++) if (ts[i] != "--test") {
                if ((ts[i] SUBSEP "") in r && !(ts[i] in mixed)) gone[ts[i]] = 1; else print "K " ts[i] }
            for (k in r) {
                split(k, kp, SUBSEP); if (kp[2] == "" || kp[1] in gone) continue
                if (lib && !index(kp[2] "::", "integration::")) continue
                ok = 1
                for (q in a) { split(q, qp, SUBSEP)
                    if (!(q in r) && qp[2] != "" && !(qp[1] in gone) && index(qp[2] "::", kp[2] "::")) ok = 0 }
                if (ok) print "S " kp[2]
            }
        }'
}

skip_args() { printf '%s\n' "$1" | sed -n 's/^S \(.*\)$/--skip \1::/p' | sort | tr '\n' ' '; }

run_zone_integration() {
    rc=0
    if has_lib; then
        skips=$(skip_args "$(rit_scan "$root/src" 1 "")")
        $cargo test -p "$p" --lib $args $sep integration:: $skips || rc=1
    fi
    targets=$(integration_targets)
    [ -n "$targets" ] || return $rc
    scan=$(rit_scan "$root/tests" "" "$targets")
    kept=$(printf '%s\n' "$scan" | sed -n 's/^K /--test /p' | tr '\n' ' ')
    skips=$(skip_args "$scan")
    [ -n "$kept" ] || return $rc
    if [ -n "$skips" ]; then $cargo test -p "$p" $kept $args $sep $skips || rc=1
    else $cargo test -p "$p" $kept $args || rc=1; fi
    return $rc
}

run_validation() {
    [ -f "$root/tests/validation/main.rs" ] || { echo "test-one: $p has no validation target"; return 0; }
    $cargo test -p "$p" --release --test validation $args
}

case "$rest" in
    "") "run_$group" ;;
    /src/*)
        [ "$group" = unit ] || { echo "test-one: a source module runs its unit tests only; use DIR=$root GROUP=$group"; exit 2; }
        # The unit run skips every test whose path holds `integration::`, and every test this module filter selects
        # has a segment ending in integration in its path, so the run would skip them all: refuse it.
        case "$rest/" in */*integration/*) echo "test-one: a module path with a segment ending in integration has no unit tests here; use DIR=$root GROUP=integration"; exit 2 ;; esac
        m=$(echo "${rest#/src/}" | sed 's|/|::|g')
        case "$args" in
            ""|-*) $cargo test -p "$p" --lib "$m::" $args $sep --skip integration:: ;;
            *) $cargo test -p "$p" --lib $args $sep --skip integration:: ;;
        esac ;;
    /tests)
        if [ "$group" = validation ]; then run_validation
        else
            targets=$(integration_targets)
            [ -n "$targets" ] || { echo "test-one: $p has no integration targets"; exit 0; }
            $cargo test -p "$p" $targets $args
        fi ;;
    /tests/validation|/tests/validation/main.rs) run_validation ;;
    /tests/*/*)
        t=${rest#/tests/}
        case "$t" in
            */*/*) ;;
            */main.rs) $cargo test -p "$p" --test "${t%/main.rs}" $args; exit ;;
        esac
        echo "test-one: DIR must name a test target, not a file inside one; use DIR=$root/tests/${t%%/*}"; exit 2 ;;
    /tests/*.rs) t=${rest##*/}; $cargo test -p "$p" --test "${t%.rs}" $args ;;
    /tests/*) $cargo test -p "$p" --test "${rest##*/}" $args ;;
    *) echo "test-one: DIR must name a crate, source module, or test target"; exit 2 ;;
esac
