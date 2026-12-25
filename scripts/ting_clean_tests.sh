#!/bin/sh
set -u
unset GIT_DIR GIT_WORK_TREE GIT_COMMON_DIR GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_PREFIX
here=$(cd "$(dirname "$0")" && pwd -P)
fails=0
made=$(mktemp -d "${TMPDIR:-/tmp}/ting_clean_tests.XXXXXX" 2>/dev/null) || { echo "ting_clean_tests: mktemp failed"; exit 1; }
[ -n "$made" ] && [ -d "$made" ] || { echo "ting_clean_tests: mktemp gave no folder"; exit 1; }
tmp=$(cd "$made" && pwd -P) || { echo "ting_clean_tests: cannot enter $made"; exit 1; }
case "$tmp" in "$here"|"$here"/*|/) echo "ting_clean_tests: refusing temporary folder $tmp"; exit 1 ;; esac
if [ "${TING_CLEAN_TESTS_NESTED:-}" = 1 ]; then rmdir "$tmp"; echo "ting_clean_tests: nested run made $tmp"; exit 9; fi
live=
cleanup() {
    if [ -n "$live" ]; then kill "$live" 2>/dev/null; fi
    if [ -d "$tmp" ]; then chmod -R u+w "$tmp" 2>/dev/null; rm -r "$tmp"; fi
}
trap cleanup EXIT
trap 'exit 130' INT TERM

pass() { echo "ok    $1"; }
fail() { echo "FAIL  $1: $2"; fails=$((fails + 1)); }

mkdir "$tmp/bin"
cat > "$tmp/bin/ccting" <<EOF
#!/bin/sh
d=\$3
while [ "\$d" != / ] && [ ! -d "\$d/.ccting" ]; do d=\$(dirname "\$d"); done
echo "\$1 \$2 \$d" >> "$tmp/ccting.log"
EOF
chmod +x "$tmp/bin/ccting"

git init -q "$tmp/main"
git -C "$tmp/main" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m base
git -C "$tmp/main" worktree add -q "$tmp/wt-a" -b a
git -C "$tmp/main" worktree add -q "$tmp/wt-b" -b b
git -C "$tmp/main" worktree add -q "$tmp/wt-c" -b c
git -C "$tmp/main" worktree add -q "$tmp/wt-a2" -b a2

index() {
    mkdir -p "$1/.ccting"
    printf '*\n' > "$1/.ccting/.gitignore"
    printf 'aaaaaaaaaa' > "$1/.ccting/ccting.db"
    printf 'bbbbb' > "$1/.ccting/ccting-search-delta.db-wal"
}
for d in main wt-a wt-a2 wt-b wt-c; do index "$tmp/$d"; done

run() { out=$(CCTING="$tmp/bin/ccting" TING_CLEAN_WAIT=1 sh "$here/ting_clean.sh" "$1" 2>&1); rc=$?; }

for w in -1 abc 1.5 "2 "; do
    out=$(CCTING="$tmp/bin/ccting" TING_CLEAN_WAIT="$w" sh "$here/ting_clean.sh" "$tmp/wt-a" 2>&1); rc=$?
    case "$rc:$out" in "2:"*"TING_CLEAN_WAIT must be"*) ;; *) fail "refuses TING_CLEAN_WAIT='$w'" "exit $rc, $out" ;; esac
done
if [ -f "$tmp/wt-a/.ccting/ccting.db" ] && [ ! -e "$tmp/ccting.log" ]; then pass "refuses a wait that is not a whole number, before touching Ting or files"; else fail "refuses a wait that is not a whole number, before touching Ting or files" "index removed or Ting called"; fi

out=$(TMPDIR="$tmp/absent" TING_CLEAN_TESTS_NESTED=1 sh "$here/ting_clean_tests.sh" 2>&1); rc=$?
case "$rc:$out" in "1:"*"mktemp"*) pass "the tests stop before any removal when mktemp fails" ;; *) fail "the tests stop before any removal when mktemp fails" "exit $rc, $out" ;; esac

run "$tmp/wt-a"
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-a/.ccting" ]; then pass "removes the checkout's own index"; else fail "removes the checkout's own index" "exit $rc, $out"; fi
case "$out" in *"15 bytes reclaimed"*) pass "reports the bytes reclaimed" ;; *) fail "reports the bytes reclaimed" "$out" ;; esac
if [ "$(cat "$tmp/wt-b/.ccting/ccting.db")" = aaaaaaaaaa ] && [ -f "$tmp/main/.ccting/ccting.db" ]; then pass "keeps the neighbouring and the main index"; else fail "keeps the neighbouring and the main index" "a neighbour's index changed"; fi
if [ "$(cat "$tmp/ccting.log")" = "project remove $tmp/wt-a" ]; then pass "unregisters exactly the checkout's own root"; else fail "unregisters exactly the checkout's own root" "$(cat "$tmp/ccting.log")"; fi
if [ "$(cat "$tmp/wt-a2/.ccting/ccting.db")" = aaaaaaaaaa ]; then pass "keeps a sibling whose name starts with the checkout's"; else fail "keeps a sibling whose name starts with the checkout's" "wt-a2's index changed"; fi

ln -s "$tmp/wt-a2" "$tmp/via-link"
run "$tmp/via-link/"
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-a2/.ccting" ] && grep -qx "project remove $tmp/wt-a2" "$tmp/ccting.log" && ! grep -q "via-link" "$tmp/ccting.log"; then pass "a linked or slash-ended path names the real root"; else fail "a linked or slash-ended path names the real root" "exit $rc, $out, $(cat "$tmp/ccting.log")"; fi

run "$tmp/wt-a"
case "$rc:$out" in "0:"*"no Ting index"*) pass "a repeat run is a no-op" ;; *) fail "a repeat run is a no-op" "exit $rc, $out" ;; esac

mkdir -p "$tmp/parent/.ccting"
printf 'parent' > "$tmp/parent/.ccting/ccting.db"
git -C "$tmp/main" worktree add -q "$tmp/parent/wt-n" -b n
lines=$(grep -c . "$tmp/ccting.log")
run "$tmp/parent/wt-n"
case "$rc:$out" in "0:"*"no Ting index"*) ;; *) fail "never unregisters the indexed parent of a checkout with no index" "exit $rc, $out" ;; esac
if [ "$(grep -c . "$tmp/ccting.log")" = "$lines" ] && [ -f "$tmp/parent/.ccting/ccting.db" ]; then pass "never unregisters the indexed parent of a checkout with no index"; else fail "never unregisters the indexed parent of a checkout with no index" "$(cat "$tmp/ccting.log")"; fi
index "$tmp/parent/wt-n"
run "$tmp/parent/wt-n"
if [ "$rc" = 0 ] && [ "$(tail -n 1 "$tmp/ccting.log")" = "project remove $tmp/parent/wt-n" ] && ! grep -qx "project remove $tmp/parent" "$tmp/ccting.log" && [ -f "$tmp/parent/.ccting/ccting.db" ]; then pass "a nested checkout with its own index unregisters itself, not its parent"; else fail "a nested checkout with its own index unregisters itself, not its parent" "exit $rc, $out, $(cat "$tmp/ccting.log")"; fi

run "$tmp/main"
case "$rc:$out" in "0:"*"main checkout"*) [ -f "$tmp/main/.ccting/ccting.db" ] && pass "refuses the main checkout" || fail "refuses the main checkout" "main index removed" ;; *) fail "refuses the main checkout" "exit $rc, $out" ;; esac

sleep 30 &
live=$!
printf '{"pid":%s,"root":"%s"}' "$live" "$tmp/wt-b" > "$tmp/wt-b/.ccting/writer.pid"
run "$tmp/wt-b"
case "$rc:$out" in "3:"*"live Ting writer"*) [ -f "$tmp/wt-b/.ccting/ccting.db" ] && pass "keeps an index a live writer holds" || fail "keeps an index a live writer holds" "index removed" ;; *) fail "keeps an index a live writer holds" "exit $rc, $out" ;; esac
if ! grep -q "wt-b" "$tmp/ccting.log"; then pass "keeps the registration while a live writer holds the index"; else fail "keeps the registration while a live writer holds the index" "$(cat "$tmp/ccting.log")"; fi
kill "$live"
wait "$live" 2>/dev/null

printf '{"pid":"","root":"%s"}' "$tmp/wt-b" > "$tmp/wt-b/.ccting/writer.pid"
run "$tmp/wt-b"
case "$rc:$out" in "3:"*"cannot tell"*"registration and files are kept"*) [ -f "$tmp/wt-b/.ccting/ccting.db" ] && pass "refuses when the writer record names no pid" || fail "refuses when the writer record names no pid" "index removed" ;; *) fail "refuses when the writer record names no pid" "exit $rc, $out" ;; esac
printf '{"pid":%s,"root":"%s"}' "$live" "$tmp/wt-b" > "$tmp/wt-b/.ccting/writer.pid"

run "$tmp/wt-b"
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-b/.ccting" ]; then pass "removes an index whose writer has ended"; else fail "removes an index whose writer has ended" "exit $rc, $out"; fi

chmod 555 "$tmp/wt-c/.ccting"
run "$tmp/wt-c"
chmod 755 "$tmp/wt-c/.ccting"
case "$rc:$out" in "1:"*"could not remove"*) [ -f "$tmp/wt-c/.ccting/ccting.db" ] && pass "reports a failed remove instead of 'removed'" || fail "reports a failed remove instead of 'removed'" "index changed" ;; *) fail "reports a failed remove instead of 'removed'" "exit $rc, $out" ;; esac

printf 'mine' > "$tmp/wt-c/.ccting/notes.txt"
run "$tmp/wt-c"
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-c/.ccting/ccting.db" ] && [ -f "$tmp/wt-c/.ccting/notes.txt" ]; then pass "removes only Ting's files"; else fail "removes only Ting's files" "exit $rc, $out"; fi

mkdir "$tmp/elsewhere"
printf 'shared' > "$tmp/elsewhere/ccting.db"
rm -f "$tmp/wt-c/.ccting/notes.txt"
rmdir "$tmp/wt-c/.ccting"
ln -s "$tmp/elsewhere" "$tmp/wt-c/.ccting"
run "$tmp/wt-c"
case "$rc:$out" in "0:"*"is a link"*) [ -f "$tmp/elsewhere/ccting.db" ] && pass "never follows a linked index" || fail "never follows a linked index" "linked target removed" ;; *) fail "never follows a linked index" "exit $rc, $out" ;; esac

index "$tmp/wt-a"
out=$(CCTING="$tmp/bin/absent" sh "$here/ting_clean.sh" "$tmp/wt-a" 2>&1); rc=$?
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-a/.ccting" ]; then pass "works with no ccting installed"; else fail "works with no ccting installed" "exit $rc, $out"; fi

mkdir -p "$tmp/plain"
index "$tmp/plain"
lines=$(grep -c . "$tmp/ccting.log")
run "$tmp/plain"
case "$rc:$out" in "2:"*"not a git checkout"*) [ -f "$tmp/plain/.ccting/ccting.db" ] && [ "$(grep -c . "$tmp/ccting.log")" = "$lines" ] && pass "refuses an unrelated root that is not a checkout, calling nothing" || fail "refuses an unrelated root that is not a checkout, calling nothing" "index removed or Ting called" ;; *) fail "refuses an unrelated root that is not a checkout, calling nothing" "exit $rc, $out" ;; esac

git init -q "$tmp/other"
git -C "$tmp/other" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m base
git -C "$tmp/other" worktree add -q "$tmp/other-wt" -b o
index "$tmp/other-wt"
index "$tmp/wt-a"
run "$tmp/wt-a"
if [ "$rc" = 0 ] && [ ! -e "$tmp/wt-a/.ccting" ] && [ "$(cat "$tmp/other-wt/.ccting/ccting.db")" = aaaaaaaaaa ] && ! grep -q "other" "$tmp/ccting.log"; then pass "keeps another repository's checkout and its registration"; else fail "keeps another repository's checkout and its registration" "exit $rc, $out, $(cat "$tmp/ccting.log")"; fi

[ "$fails" = 0 ] && echo "ting_clean_tests: all passed" || { echo "ting_clean_tests: $fails failed"; exit 1; }
