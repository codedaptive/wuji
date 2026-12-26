use gitio::Git;
use wuji_api::{GitRefs, GitRepo};

use crate::{json, support::{raw, write, Fixture}};

#[test]
fn save_push_in_a_checkout_with_an_unfinished_rebase_and_unborn_head_names_the_checkout() {
    let f = Fixture::plain();
    let remote = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", remote.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", remote.to_str().unwrap()]);
    raw(&f.git, &["push", "-q", "cloud", "refs/heads/main:refs/heads/topic"]);
    let bare = Git::new(remote);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", "main", "--branch", "topic", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    let checkout = f.root.join("checkout");
    let checkout_path = checkout.to_str().unwrap();
    write(&checkout, "src/file", b"checkout work\n");
    json::check(f.command(&checkout, &["--json", "save", "save checkout work"]).output().unwrap(), "save", 0, "saved");
    let old = f.git.read_ref("refs/heads/topic").unwrap().unwrap();
    let parent = f.commit(&f.base, &[("src/upstream", b"parent work\n")], "parent work\n");
    raw(&f.git, &["update-ref", "refs/heads/main", parent.as_str(), f.base.as_str()]);
    json::check(f.command(&checkout, &["--json", "join"]).output().unwrap(), "join", 0, "rebased");
    let tip = f.git.read_ref("refs/heads/topic").unwrap().unwrap();
    assert_ne!(tip, old);
    raw(&f.git, &["-C", checkout_path, "read-tree", old.as_str()]);
    raw(&f.git, &["-C", checkout_path, "symbolic-ref", "HEAD", "refs/heads/unborn"]);
    let index = raw(&f.git, &["-C", checkout_path, "write-tree"]);
    assert_eq!(index, raw(&f.git, &["rev-parse", &format!("{old}^{{tree}}")]));
    assert_ne!(index, raw(&f.git, &["rev-parse", &format!("{tip}^{{tree}}")]));
    let remote_before = bare.read_ref("refs/heads/topic").unwrap();
    assert_eq!(remote_before.as_ref(), Some(&f.base));
    let report = json::check(f.command(&checkout, &["--json", "save-push", "save checkout work"]).output().unwrap(), "save-push", 3, "refused");
    assert_eq!(report.text("owner"), "the folder's HEAD");
    assert_eq!(report.text("next"), "check out the checkout's branch in the folder, then repeat the same command");
    assert_eq!(f.git.read_ref("refs/heads/topic").unwrap(), Some(tip));
    assert_eq!(bare.read_ref("refs/heads/topic").unwrap(), remote_before);
}
