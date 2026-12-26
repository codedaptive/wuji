// codechi:test zit
use crate::{json::check, support::{oid, raw, stdin, write, Fixture}};
use std::fs;
use testkit::{path_with_first, raw_git, write_git_path_shim};
use wuji_api::{GitObjects, GitRepo};

#[test]
fn checkout_resolve_base_read_failure_lists_not_replayed() {
    let f = Fixture::new();
    let checkout = f.root.join("checkout");
    check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", checkout.to_str().unwrap(), "--parent", "main", "--branch", "work-x", "--paths", "src", "sub"]).output().unwrap(), "folder", 0, "made");
    let bad = f.commit(&f.base, &[("src/file", b"checkout work\n")], "conflict\n");
    let line = f.commit(&bad, &[("src/line", b"line\n")], "line\n");
    let partner = f.commit(&f.base, &[("src/partner", b"partner\n")], "partner\n");
    let tree = f.git.commit_info(&line).unwrap().tree;
    let bridge = oid(&raw_git(f.git.repo(), &["commit-tree", tree.as_str(), "-p", line.as_str(), "-p", partner.as_str()], &stdin(b"bridge\n")).stdout);
    let tip = f.commit(&bridge, &[("src/last", b"last\n")], "last\n");
    let local = gitio::Git::new(&checkout);
    raw(&local, &["read-tree", "-m", "-u", f.base.as_str(), tip.as_str()]);
    raw(&f.git, &["update-ref", "refs/heads/work-x", tip.as_str()]);
    let parent = f.commit(&f.base, &[("src/file", b"parent work\n")], "parent\n");
    raw(&f.git, &["update-ref", "refs/heads/main", parent.as_str()]);
    check(f.command(&checkout, &["--json", "join"]).output().unwrap(), "join", 1, "conflicted");
    check(f.command(&checkout, &["--json", "resolve"]).output().unwrap(), "resolve", 1, "files-written");
    let git_dir = f.git.git_dir(&checkout).unwrap();
    let state = git_dir.join("wuji-join.json");
    let text = fs::read_to_string(&state).unwrap();
    let paused: serde_json::Value = serde_json::from_str(&text).unwrap();
    let old = format!("\"remaining\":{}", serde_json::to_string(&paused["remaining"]).unwrap());
    let new = format!("\"remaining\":{}", serde_json::to_string(&[line.as_str(), partner.as_str(), bridge.as_str(), tip.as_str()]).unwrap());
    let updated = text.replacen(&old, &new, 1);
    assert_ne!(updated, text);
    fs::write(state, updated).unwrap();
    write(&checkout, "src/file", b"chosen resolution\n");
    let record = git_dir.join("wuji-folder.json");
    let marker = f.root.join("record-removed");
    let shim = f.root.join("resolve-git-shim");
    fs::create_dir(&shim).unwrap();
    write_git_path_shim(&shim, br#"
if [ -f "$WUJI_RECORD" ] && [ ! -e "$WUJI_MARKER" ]; then
    case "$(cat "$WUJI_RECORD")" in
        *"$WUJI_PARENT"*) cp "$WUJI_RECORD" "$WUJI_MARKER"; rm "$WUJI_RECORD" ;;
    esac
fi
exec "$real_git" "$@"
"#).unwrap();
    let output = f.command(&checkout, &["--json", "resolve"])
        .env("PATH", path_with_first(&shim))
        .env("WUJI_RECORD", &record)
        .env("WUJI_MARKER", &marker)
        .env("WUJI_PARENT", parent.as_str())
        .output().unwrap();
    assert!(marker.is_file(), "record was not removed after its base was rewritten; output: {output:?}; record: {:?}", fs::read_to_string(&record));
    assert!(!record.exists());
    let report = check(output, "resolve", 5, "failed");
    assert_eq!(report.strings("lines")[0], format!("{} not replayed: a bridge merge keeps it as a partner's commit", &partner.as_str()[..12]));
    assert_eq!(report.strings("not_replayed"), &[partner.to_string()]);
}
