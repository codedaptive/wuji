// codechi:test rit
use crate::guard_fixture::Guard;
use wuji_api::GitRefs;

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
    let evidence = format!("refs/wuji/evidence/approval/{}", g.f.base);
    let loose = g.f.common.join(&evidence);
    std::fs::create_dir_all(loose.parent().unwrap()).unwrap();
    std::fs::write(loose, format!("{}\n", g.f.base)).unwrap();
    pack_preserves_refs(&g, &["refs/heads/main", "refs/heads/integration", evidence.as_str()]);
}

#[test]
fn guard_packs_still_refuses_direct_integration_deletion() {
    let g = Guard::new();
    let before = g.branches();
    g.no_move(&before, g.output(&["update-ref", "-d", "refs/heads/integration"]),
        "only Wuji moves refs/heads/integration");
    assert_eq!(g.f.git.read_ref("refs/heads/integration").unwrap(), Some(g.f.base.clone()));
}

#[test]
fn guard_packs_passes_with_an_undecodable_config() {
    let g = Guard::new();
    std::fs::write(g.f.common.join("wuji/config.json"), b"not json").unwrap();
    pack_preserves_refs(&g, &["refs/heads/main", "refs/heads/integration"]);
}
