use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use crate::{json, support::{raw, set_identity, write, Fixture}};

#[test]
fn push_a_local_branch() {
    let mut failures = Vec::new();
    for case in ["first", "repeat", "ahead", "diverged", "missing", "configured-remote", "no-remote", "no-config-remote", "no-config", "slash-branch", "joined-parent"] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::plain();
            let git = if matches!(case, "no-remote" | "no-config-remote" | "no-config") {
                let repo = f.root.join("without-config");
                raw(&f.git, &["init", "-q", "--initial-branch=main", repo.to_str().unwrap()]);
                set_identity(&repo);
                let git = Git::new(repo.clone());
                write(&repo, "base.txt", b"base\n");
                raw(&git, &["add", "-A"]);
                raw(&git, &["commit", "-qm", "base"]);
                if case == "no-remote" {
                    json::check(f.command(&repo, &["--json", "--actor", "test", "init"]).output().unwrap(), "init", 0, "written");
                }
                git
            } else {
                Git::new(f.git.repo())
            };
            let path = f.root.join("cloud.git");
            raw(&git, &["init", "-q", "--bare", "--initial-branch=main", path.to_str().unwrap()]);
            raw(&git, &["remote", "add", "origin", path.to_str().unwrap()]);
            raw(&git, &["remote", "add", "cloud", path.to_str().unwrap()]);
            let bare = Git::new(path.clone());
            if case == "joined-parent" {
                raw(&git, &["checkout", "-q", "--detach"]);
                let checkout = f.root.join("checkout");
                json::check(f.command(git.repo(), &["--json", "--actor", "test", "folder", "new", checkout.to_str().unwrap(), "--parent", "main", "--branch", "topic", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
                write(&checkout, "src/file", b"joined work\n");
                json::check(f.command(&checkout, &["--json", "save", "save checkout work"]).output().unwrap(), "save", 0, "saved");
                let before = git.read_ref("refs/heads/main").unwrap().unwrap();
                json::check(f.command(&checkout, &["--json", "join"]).output().unwrap(), "join", 0, "joined");
                assert_ne!(git.read_ref("refs/heads/main").unwrap().unwrap(), before);
            }
            let tip = git.read_ref("refs/heads/main").unwrap().unwrap();
            let refs = raw(&git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"]);
            let push = |branch: &str, explicit: bool, exit: i32, outcome: &str| {
                let mut args = vec!["--json", "--actor", "test", "push", branch];
                if explicit { args.extend(["--remote", "cloud"]); }
                json::check(f.command(git.repo(), &args).output().unwrap(), "push", exit, outcome)
            };
            if case == "slash-branch" {
                raw(&git, &["branch", "feature/x", "main"]);
                let answer = push("feature/x", true, 0, "pushed");
                assert_eq!(answer.text("ref"), "refs/heads/feature/x");
                assert_eq!(bare.read_ref("refs/heads/feature/x").unwrap(), Some(tip.clone()));
                return;
            }
            if case == "missing" {
                let answer = json::check(f.command(git.repo(), &["--json", "--actor", "test", "push", "missing", "--remote", "cloud"]).output().unwrap(), "push", 3, "refused");
                assert!(answer.strings("lines").iter().any(|line| line == "missing does not exist"));
                assert_eq!(answer.text("next"), "name a local branch: ccwuji push <branch>");
                assert_eq!(bare.read_ref("refs/heads/main").unwrap(), None);
            } else if case == "no-remote" || case == "no-config" {
                let answer = push("main", false, 2, "bad-config");
                assert_eq!(answer.strings("lines"), ["no remote is named, so push has nowhere to push; nothing ran"]);
                assert_eq!(answer.text("next"), "ccwuji push <branch> --remote <name>, or ccwuji init --remote <name> --replace");
                assert_eq!(bare.read_ref("refs/heads/main").unwrap(), None);
            } else {
                let explicit = case != "configured-remote";
                let remote = if explicit { "cloud" } else { "origin" };
                let first = push("main", explicit, 0, "pushed");
                assert_eq!(first.text("next"), "nothing to do");
                assert_eq!(first.text("branch"), "main");
                assert_eq!(first.text("commit"), tip.as_str());
                assert_eq!(first.text("remote"), remote);
                assert_eq!(first.text("ref"), "refs/heads/main");
                assert_eq!(first.text("remote_commit"), tip.as_str());
                assert!(first.is_null("reason"));
                assert_eq!(bare.read_ref("refs/heads/main").unwrap(), Some(tip.clone()));
                if case == "repeat" {
                    let answer = push("main", true, 0, "already-pushed");
                    assert_eq!(answer.text("remote_commit"), tip.as_str());
                    assert_eq!(answer.text("next"), "nothing to do");
                }
                if case == "ahead" || case == "diverged" {
                    let clone = f.root.join("publisher");
                    raw(&f.git, &["clone", "-q", "-b", "main", path.to_str().unwrap(), clone.to_str().unwrap()]);
                    set_identity(&clone);
                    let other = Git::new(clone.clone());
                    if case == "diverged" { raw(&other, &["checkout", "-q", "--orphan", "different"]); }
                    write(&clone, "publisher.txt", b"another commit\n");
                    raw(&other, &["add", "-A"]);
                    raw(&other, &["commit", "-qm", "another commit"]);
                    let remote_tip = other.read_ref(if case == "ahead" { "refs/heads/main" } else { "refs/heads/different" }).unwrap().unwrap();
                    raw(&other, &["push", "-q", "--force", "origin", "HEAD:refs/heads/main"]);
                    if case == "ahead" { raw(&git, &["fetch", "-q", "cloud", "main"]); }
                    let answer = if case == "ahead" { push("main", true, 0, "remote-ahead") } else { push("main", true, 3, "remote-diverged") };
                    assert_eq!(answer.text("remote_commit"), remote_tip.as_str());
                    assert_eq!(bare.read_ref("refs/heads/main").unwrap(), Some(remote_tip));
                    if case == "ahead" {
                        assert_eq!(answer.text("next"), "nothing to do");
                    }
                    if case == "diverged" {
                        assert_eq!(answer.text("owner"), "whoever else pushed refs/heads/main to cloud");
                        assert_eq!(answer.text("next"), "decide which line stands; Wuji pushes a branch only forward");
                    }
                }
            }
            assert_eq!(raw(&git, &["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/"]), refs);
            assert!(raw(&bare, &["for-each-ref", "--format=%(refname)", "refs/wuji/evidence/"]).is_empty());
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
