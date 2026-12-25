// codechi:test rit
//! SPEC-land 11 RIT: run_publish_hotfix -> Land checked push/Oplog intent, plus the installed guard-hook binary.
//! The identical evidenced commit is refused by direct Git first, then published by Wuji; this is not a no-op push.
use crate::{evidence::Guarded, support::{raw, write_fixture_rule}};
use gitio::Git;
use wuji_api::{GitRefs, GitRepo};

#[test]
fn hotfix_only_evidence_passes_the_installed_guard_but_the_same_commit_cannot_be_pushed_directly() {
    let g = Guarded::new();
    write_fixture_rule(g.h.f.git.repo(), &g.h.f.init_args,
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
