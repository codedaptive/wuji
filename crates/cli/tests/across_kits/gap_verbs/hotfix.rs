// codechi:test rit
use crate::{evidence::Guarded, json::check, support::{raw, set_identity, write, write_fixture_rule}};
use gitio::{Git, Oid};
use std::path::Path;

const HOTFIX_RULE: &[&str] = &["--require-publish", "ccjin-proven", "--require-hotfix", "hotfix-reviewed"];

fn publish_from_clone(origin: &Guarded, rule: &[&str], exit: i32, outcome: &str) -> (Git, Oid, crate::json::Report) {
    let f = &origin.h.f;
    write_fixture_rule(&f.git.repo, &f.init_args, rule).unwrap();
    assert!(f.common.join("wuji/guard.json").is_file());
    let path = f.root.join("publisher");
    raw(&f.git, &["clone", "--no-local", "-b", "main", f.git.repo.to_str().unwrap(), path.to_str().unwrap()]);
    set_identity(&path);
    let clone = Git::new(&path);
    raw(&clone, &["checkout", "-q", "--detach"]);
    raw(&clone, &["branch", "integration", "main"]);
    write_fixture_rule(&path, &f.init_args, HOTFIX_RULE).unwrap();
    write(&path, "src/file", b"hotfix\n");
    raw(&clone, &["commit", "-qam", "hotfix"]);
    let fix = clone.rev_parse("HEAD").unwrap().unwrap();
    let run = |words: &[&str], code, expected: &str| {
        let mut cmd = origin.command(Path::new(env!("CARGO_BIN_EXE_ccwuji")), &["--json", "--actor", "hotfix-rit"]);
        check(cmd.current_dir(&path).args(words).output().unwrap(), words[0], code, expected)
    };
    run(&["evidence", "add", "hotfix-reviewed", fix.as_str()], 0, "recorded");
    let report = run(&["publish-hotfix", fix.as_str()], exit, outcome);
    assert!(raw(&f.git, &["for-each-ref", "refs/wuji/incoming/"]).is_empty());
    (clone, fix, report)
}

#[test]
fn clone_publishes_hotfix_and_evidence_into_guarded_origin() {
    let origin = Guarded::new();
    let (clone, fix, report) = publish_from_clone(&origin, HOTFIX_RULE, 0, "published");
    assert!(report.flag("pushed"));
    let evidence = format!("refs/wuji/evidence/{fix}/hotfix-reviewed");
    let record = clone.read_ref(&evidence).unwrap().unwrap();
    assert_eq!(origin.h.f.git.read_ref("refs/heads/main").unwrap(), Some(fix));
    assert_eq!(origin.h.f.git.read_ref(&evidence).unwrap(), Some(record));
    let records = origin.h.f.records();
    for kind in ["evidence-fetched", "publish-hotfix-received"] {
        assert!(records.iter().any(|r| r.kind == kind && r.phase == oplog::OpPhase::Done), "missing Done {kind}");
    }
}

#[test]
fn guarded_origin_refuses_clone_hotfix_missing_publish_evidence_without_moving_branches() {
    let origin = Guarded::new();
    let (clone, _, report) = publish_from_clone(&origin, &["--require-publish", "ccjin-proven"], 3, "push-refused");
    assert_eq!(report.text("refname"), "refs/heads/main");
    assert_eq!(report.text("refusal"), "the origin's rule lacks ccjin-proven");
    assert!(!report.flag("pushed"));
    assert_eq!(report.lines(), "origin refused refs/heads/main: the origin's rule lacks ccjin-proven");
    let f = &origin.h.f;
    assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.base.clone()));
    for branch in ["refs/heads/main", "refs/heads/integration"] {
        assert_eq!(clone.read_ref(branch).unwrap(), Some(f.base.clone()), "{branch}");
    }
}

#[test]
fn hotfix_only_evidence_passes_the_installed_guard_but_the_same_commit_cannot_be_pushed_directly() {
    let g = Guarded::new();
    write_fixture_rule(&g.h.f.git.repo, &g.h.f.init_args,
        &["--require-land", "approval", "--require-publish", "ccjin-proven", "--require-hotfix", "hotfix-reviewed"]).unwrap();
    let fix = g.candidate();
    let evidence_ref = g.record("hotfix-reviewed", &fix);
    let refs = raw(&g.h.f.git, &["for-each-ref", "--format=%(refname)", &format!("refs/wuji/evidence/{fix}/")]);
    assert_eq!(String::from_utf8(refs).unwrap(), format!("{evidence_ref}\n"), "no approval or publish name exists");
    let target = format!("{fix}:refs/heads/main");
    let before = g.observe();
    let direct = g.command(&testkit::real_git(), &["push", "origin", &target]).output().unwrap();
    assert!(!direct.status.success(), "direct push unexpectedly allowed: {direct:?}");
    let diagnostics = format!("{}{}", String::from_utf8_lossy(&direct.stdout), String::from_utf8_lossy(&direct.stderr));
    assert!(diagnostics.contains("refs/heads/main"), "guard must name the protected ref: {direct:?}");
    assert_eq!(g.observe(), before, "the refused push must leave local and remote state unchanged");
    let done = g.app(&["publish-hotfix", fix.as_str()], 0, "published");
    assert!(done.flag("pushed"));
    assert!(done.flag("integration_followed"));
    let remote = Git::new(&g.h.bare);
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(fix.clone()));
    assert_eq!(g.h.f.git.read_ref("refs/heads/main").unwrap(), Some(fix.clone()));
    assert_eq!(g.h.f.git.read_ref("refs/heads/integration").unwrap(), Some(fix.clone()));
    assert_eq!(remote.read_ref(&evidence_ref).unwrap(), g.h.f.git.read_ref(&evidence_ref).unwrap());
    assert!(!g.h.f.common.join("wuji/landing.json").exists(), "a hotfix never creates a batch");
    assert_eq!(g.h.f.blob(&fix, "src/file"), b"evidence-bound work\n");
}
