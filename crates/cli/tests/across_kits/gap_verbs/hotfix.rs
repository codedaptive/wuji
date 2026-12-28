// codechi:test rit
use crate::guarded::Guarded;
use gitio::Git;
use wuji_api::GitRefs;

#[test]
fn hotfix_passes_the_installed_guard_but_the_same_commit_cannot_be_pushed_directly() {
    let g = Guarded::new();
    let fix = g.candidate();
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
    assert!(!g.h.f.common.join("wuji/landing.json").exists(), "a hotfix never creates a batch");
    assert_eq!(g.h.f.blob(&fix, "src/file"), b"guarded work\n");
}
