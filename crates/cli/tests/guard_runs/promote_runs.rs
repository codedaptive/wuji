// codechi:test rit
use gitio::Git;
use testkit::path_with_first;
use wuji_api::{GitRefs, GitRepo};

use crate::guard_host_env::GuardHostEnv;
use crate::{hook_bin::hook_bin, json, support::{raw, Fixture}};

fn promote_case(case: &str) {
    let f = Fixture::plain();
    let remote_path = f.root.join("origin.git");
    raw(&f.git, &["init", "--bare", "--initial-branch=main", remote_path.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
    raw(&f.git, &["push", "origin", "main:refs/heads/main"]);
    let remote = Git::new(&remote_path);
    let c1 = f.commit(&f.base, &[("src/file", b"first\n")], "first\n");
    let c2 = f.commit(&c1, &[("src/file", b"second\n")], "second\n");
    let c3 = f.commit(&f.base, &[("src/file", b"sibling\n")], "sibling\n");
    raw(&f.git, &["update-ref", "refs/heads/work", c2.as_str()]);
    let initial = match case {
        "created" => None,
        "moved" => Some(&c1),
        _ => Some(&c2),
    };
    if let Some(old) = initial {
        raw(&f.git, &["update-ref", "refs/heads/candidate", old.as_str()]);
        raw(&f.git, &["push", "origin", "candidate:refs/heads/candidate"]);
    }
    let path = path_with_first(&hook_bin(&f.root));
    let run = |args: &[&str]| f.command(f.git.repo(), args).envs(GuardHostEnv).env("PATH", &path).output().unwrap();
    let init = run(&["--json", "--actor", "a", "init", "--", "--origin", "main", "--integration", "integration",
        "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt", "--build-dir", "d/",
        "--floor-bytes", "0", "--require-none", "--replace"]);
    json::read(init, "init", 0);
    let install = run(&["guard", "install", "--protect", "candidate", "--actor", "a", "--json"]);
    json::read(install, "guard", 0);

    let (branch, target, exit, outcome) = match case {
        "created" => ("candidate", &c1, 0, "promoted"),
        "moved" => ("candidate", &c2, 0, "promoted"),
        "held" => ("candidate", &c2, 0, "held"),
        "backward" => ("candidate", &c3, 3, "not-forward"),
        "other" => ("other", &c2, 3, ""),
        "origin" => ("main", &c2, 3, ""),
        _ => unreachable!(),
    };
    if case == "other" || case == "origin" {
        let result = run(&["promote", branch, target.as_str(), "--actor", "a"]);
        assert_eq!(result.status.code(), Some(exit), "{result:?}");
    } else {
        let report = json::check(run(&["promote", branch, target.as_str(), "--actor", "a", "--json"]), "promote", exit, outcome);
        if exit == 0 {
            assert_eq!(report.text("branch"), "candidate");
            assert_eq!(report.text("to"), target.as_str());
            assert_eq!(report.flag("pushed"), case != "held");
            if case == "created" { assert!(report.is_null("from")); }
            if case == "moved" { assert_eq!(report.text("from"), c1.as_str()); }
        }
    }
    let expected = if case == "created" { &c1 } else { &c2 };
    assert_eq!(f.git.read_ref("refs/heads/candidate").unwrap().as_ref(), Some(expected));
    assert_eq!(remote.read_ref("refs/heads/candidate").unwrap().as_ref(), Some(expected));
    if case == "other" {
        assert_eq!(f.git.read_ref("refs/heads/other").unwrap(), None);
        assert_eq!(remote.read_ref("refs/heads/other").unwrap(), None);
    }
    if case == "origin" {
        assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.base.clone()));
        assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(f.base.clone()));
    }
}

macro_rules! promote_rows {
    ($($name:ident: $case:literal),+ $(,)?) => { $(
        #[test]
        fn $name() { promote_case($case); }
    )+ };
}
promote_rows!(
    wo_cli_promote_created: "created",
    wo_cli_promote_moved: "moved",
    wo_cli_promote_held: "held",
    wo_cli_promote_backward: "backward",
    wo_cli_promote_other: "other",
    wo_cli_promote_origin: "origin",
);
