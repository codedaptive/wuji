// codechi:test rit
use crate::{guard_fixture::Guard, json::check, support::write_fixture_rule};
use wuji_api::{GitRefs, GitRepo};

fn pack_preserves_refs(g: &Guard, refs: &[&str]) {
    let before: Vec<_> = refs.iter().map(|name| {
        assert!(g.f.common.join(name).is_file(), "{name} must start loose");
        let output = g.output(&["rev-parse", "--verify", name]);
        assert!(output.status.success(), "{name}: {output:?}");
        output.stdout
    }).collect();

    let packed = g.output(&["pack-refs", "--all"]);
    assert_eq!(packed.status.code(), Some(0), "pack-refs: {}", String::from_utf8_lossy(&packed.stderr));
    let packed_refs = std::fs::read_to_string(g.f.common.join("packed-refs")).unwrap();
    for (name, oid) in refs.iter().zip(&before) {
        let output = g.output(&["rev-parse", "--verify", name]);
        assert!(output.status.success(), "{name}: {output:?}");
        assert_eq!(&output.stdout, oid, "{name} moved");
        assert!(packed_refs.lines().any(|line| line == format!("{} {name}", String::from_utf8_lossy(oid).trim())),
            "{name} missing from packed-refs");
    }
}

#[test]
fn guard_packs_preserves_guarded_and_evidence_refs() {
    let g = Guard::new();
    write_fixture_rule(g.f.git.repo(), &g.f.init_args, &["--require-publish", "approval"]).unwrap();
    let words = ["--actor", "guard-validation", "--json", "evidence", "add", "approval", g.f.base.as_str()];
    let report = check(g.ccwuji(&words), "evidence", 0, "recorded");
    let evidence = report.text("ref").to_string();
    pack_preserves_refs(&g, &["refs/heads/main", "refs/heads/integration", evidence.as_str()]);
}

#[test]
fn guard_packs_without_publish_evidence() {
    let g = Guard::new();
    write_fixture_rule(g.f.git.repo(), &g.f.init_args, &["--require-publish", "approval"]).unwrap();
    pack_preserves_refs(&g, &["refs/heads/main", "refs/heads/integration"]);
}

#[test]
fn guard_packs_with_bad_config() {
    let g = Guard::new();
    std::fs::write(g.f.common.join("wuji/config.json"), b"not json").unwrap();
    pack_preserves_refs(&g, &["refs/heads/main", "refs/heads/integration"]);
}

#[test]
fn guard_packs_still_refuses_direct_integration_deletion() {
    let g = Guard::new();
    let before = g.branches();
    g.no_move(&before, g.output(&["update-ref", "-d", "refs/heads/integration"]),
        "only Wuji moves refs/heads/integration");
    assert_eq!(g.f.git.read_ref("refs/heads/integration").unwrap(), Some(g.f.base.clone()));
}
