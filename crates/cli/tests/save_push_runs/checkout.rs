use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use crate::{json, support::{raw, write, Fixture}};

#[test]
fn save_push_in_a_checkout_with_a_deleted_branch_names_the_checkout() {
    let f = Fixture::plain();
    let remote = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", remote.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", remote.to_str().unwrap()]);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", "main", "--branch", "topic", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    raw(&f.git, &["update-ref", "-d", "refs/heads/topic"]);
    let checkout = f.root.join("checkout");
    let report = json::check(f.command(&checkout, &["--json", "save-push"]).output().unwrap(), "save-push", 3, "refused");
    assert_eq!(report.text("owner"), "this checkout");
    assert_eq!(report.text("next"), "make the checkout again with ccwuji folder new, then ccwuji save-push");
}

#[test]
fn save_push_in_a_checkout_keeps_the_rewritten_remote_branch() {
    let f = Fixture::plain();
    let remote = f.root.join("cloud.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", remote.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "cloud", remote.to_str().unwrap()]);
    let bare = Git::new(remote);
    json::read(f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--checkpoint-remote", "cloud", "--replace"]).output().unwrap(), "init", 0);
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", "main", "--branch", "topic", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    let checkout = f.root.join("checkout");
    write(&checkout, "src/file", b"checkout work\n");
    let first = json::check(f.command(&checkout, &["--json", "save-push", "save checkout work"]).output().unwrap(), "save-push", 0, "pushed");
    assert_eq!(first.text("next"), "nothing to do");
    let saved = f.git.read_ref("refs/heads/topic").unwrap().unwrap();
    assert_eq!(first.text("commit"), saved.as_str());
    assert_eq!(first.text("ref"), "refs/heads/topic");
    assert_eq!(first.text("remote_commit"), saved.as_str());
    assert_eq!(bare.read_ref("refs/heads/topic").unwrap(), Some(saved.clone()));

    let parent = f.commit(&f.base, &[("src/upstream", b"parent work\n")], "parent work\n");
    raw(&f.git, &["update-ref", "refs/heads/main", parent.as_str(), f.base.as_str()]);
    json::check(f.command(&checkout, &["--json", "join"]).output().unwrap(), "join", 0, "rebased");
    let rewritten = f.git.read_ref("refs/heads/topic").unwrap().unwrap();
    assert_ne!(rewritten, saved);
    let second = json::check(f.command(&checkout, &["--json", "save-push"]).output().unwrap(), "save-push", 0, "pushed");
    assert_eq!(second.text("next"), "nothing to do");
    let kept = format!("refs/wuji/kept/topic/{saved}");
    assert_eq!(second.text("kept"), kept);
    assert_eq!(second.text("remote_commit"), rewritten.as_str());
    assert_eq!(bare.read_ref(&kept).unwrap(), Some(saved));
    assert_eq!(bare.read_ref("refs/heads/topic").unwrap(), Some(rewritten));
    let repeat = json::check(f.command(&checkout, &["--json", "save-push"]).output().unwrap(), "save-push", 0, "already-pushed");
    assert_eq!(repeat.text("next"), "nothing to do");
}
