#!/bin/sh
set -u
unset GIT_DIR GIT_WORK_TREE GIT_COMMON_DIR GIT_INDEX_FILE GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_PREFIX
if [ $# -ne 1 ] || [ -z "$1" ]; then echo "usage: ting_clean.sh <checkout>"; exit 2; fi
ccting=${CCTING:-ccting}
wait_secs=${TING_CLEAN_WAIT:-10}
case "$wait_secs" in
    ""|*[!0-9]*) echo "tingclean: TING_CLEAN_WAIT must be a whole number of seconds, not '$wait_secs'; nothing removed"; exit 2 ;;
esac

dir=$(cd "$1" 2>/dev/null && pwd -P) || { echo "tingclean: no checkout at $1; nothing removed"; exit 2; }
git_dir=$(git -C "$dir" rev-parse --path-format=absolute --git-dir 2>/dev/null) || git_dir=
common=$(git -C "$dir" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || common=
if [ -z "$git_dir" ] || [ -z "$common" ]; then echo "tingclean: $dir is not a git checkout; nothing removed"; exit 2; fi
if [ "$(cd "$git_dir" && pwd -P)" = "$(cd "$common" && pwd -P)" ]; then
    echo "tingclean: $dir is the repository's main checkout, whose index the other checkouts share; nothing removed"
    exit 0
fi

index="$dir/.ccting"
if [ -L "$index" ]; then echo "tingclean: $index is a link, not this checkout's own index; nothing removed"; exit 0; fi

refuse() { echo "tingclean: $dir $1; nothing removed"; exit 2; }

folder_record() {
    python3 -I -c '
import json, sys
try:
    record = json.load(open(sys.argv[1]))
except (OSError, ValueError):
    sys.exit(1)
if not isinstance(record, dict):
    sys.exit(1)
fields = [record.get("kind")]
if fields[0] == "request":
    fields += [record.get("zone"), record.get("request")]
if not all(isinstance(field, str) and field and field.isprintable() for field in fields):
    sys.exit(1)
print("\t".join(fields))
' "$git_dir/wuji-folder.json" 2>/dev/null
}

record=$(folder_record) || refuse "has no Wuji folder record"
IFS=$(printf '\t') read -r kind zone request <<EOF
$record
EOF
[ "$kind" = request ] || refuse "is a $kind folder, not a request"
git check-ref-format "refs/heads/req/$zone/$request" || refuse "has an invalid Wuji folder record"
req=$(git -C "$dir" rev-parse --verify --quiet "refs/heads/req/$zone/$request^{commit}") &&
    git -C "$dir" merge-base --is-ancestor "$req" "refs/heads/zone/$zone" 2>/dev/null ||
    refuse "is not joined to zone $zone"
status=$(git --no-optional-locks -C "$dir" status --porcelain --untracked-files=all 2>/dev/null) && [ -z "$status" ] ||
    refuse "has unsaved changes"

unregister() {
    if [ -L "$index" ] || [ ! -d "$index" ]; then
        echo "tingclean: $dir has no Ting index of its own; its registration is untouched, since Ting would resolve a parent"
        return 0
    fi
    if command -v "$ccting" >/dev/null 2>&1; then
        "$ccting" project remove "$dir" >/dev/null 2>&1 || echo "tingclean: ccting project remove $dir failed; its registration may remain"
    fi
}

if [ ! -d "$index" ]; then echo "tingclean: no Ting index in $dir; its registration is untouched; 0 bytes reclaimed"; exit 0; fi

writer_state() {
    [ -f "$index/writer.pid" ] || { echo none; return 0; }
    command -v python3 >/dev/null 2>&1 || { echo unreadable; return 0; }
    python3 -I -c '
import json, os, sys
try:
    record = json.load(open(sys.argv[1]))
except (OSError, ValueError):
    print("unreadable"); sys.exit(0)
if not isinstance(record, dict):
    print("unreadable"); sys.exit(0)
if record.get("root") != sys.argv[2]:
    print("none"); sys.exit(0)
pid = record.get("pid")
if isinstance(pid, bool) or not isinstance(pid, int) or pid <= 0:
    print("unreadable"); sys.exit(0)
try:
    os.kill(pid, 0)
except ProcessLookupError:
    print("none"); sys.exit(0)
except PermissionError:
    pass
print(pid)
' "$index/writer.pid" "$dir"
}

await_no_writer() {
    waited=0
    while :; do
        state=$(writer_state)
        if [ "$state" = unreadable ]; then echo "tingclean: cannot tell from $index/writer.pid whether a Ting writer is live; $1"; exit 3; fi
        if [ "$state" = none ]; then return 0; fi
        if [ "$waited" -ge "$wait_secs" ]; then
            echo "tingclean: a live Ting writer (pid $state) still holds $index; $1"
            exit 3
        fi
        sleep 1
        waited=$((waited + 1))
    done
}

await_no_writer "its Ting registration and files are kept"
unregister
await_no_writer "its Ting registration was removed but its files are kept"

bytes=0
failed=
for f in "$index"/ccting*.db "$index"/ccting*.db-wal "$index"/ccting*.db-shm "$index/writer.pid" "$index/.gitignore"; do
    [ -f "$f" ] || continue
    size=$(wc -c < "$f" | tr -d ' ')
    if rm -f "$f" 2>/dev/null && [ ! -e "$f" ]; then
        case "$f" in */.gitignore) ;; *) bytes=$((bytes + size)) ;; esac
    else
        failed="$failed ${f##*/}"
    fi
done
if [ -n "$failed" ]; then
    echo "tingclean: could not remove$failed in $index; $bytes bytes reclaimed before the failure"
    exit 1
fi
if [ -z "$(ls -A "$index")" ]; then
    if rmdir "$index" 2>/dev/null; then echo "tingclean: removed $index; $bytes bytes reclaimed"; exit 0; fi
    echo "tingclean: removed the Ting databases but could not remove the empty folder $index; $bytes bytes reclaimed"
    exit 1
fi
echo "tingclean: removed the Ting databases in $index; $bytes bytes reclaimed; other files there are kept"
