// codechi:test rit
use crate::fixture::{fix, oid, without, Fixture, ZONE_REF};
use land::SquashPartAnswer;

#[test]
fn not_joined_refuses_without_and_fix_without_writes() {
    for is_fix in [false, true] {
        let fx = Fixture::new();
        let one = fx.commit(&fx.base, "one", "one\n", "one");
        fx.set_ref(ZONE_REF, &one);
        if is_fix { fx.squash(); }
        let refs = fx.refs_snapshot();
        let log = fx.oplog();
        let part = if is_fix { fix("missing") } else { without(&["missing"]) };
        assert_eq!(fx.part(&part), SquashPartAnswer::NotJoined { request: "missing".into() });
        assert_eq!(fx.refs_snapshot(), refs);
        assert_eq!(fx.oplog(), log);
    }
}

#[test]
fn fix_requires_an_unpublished_squash_without_writes() {
    for published in [false, true] {
        let fx = Fixture::new();
        let one = fx.commit(&fx.base, "one", "one\n", "one");
        fx.set_ref(ZONE_REF, &one);
        if published {
            let squash = fx.squash();
            fx.set_ref("refs/heads/main", &squash.commit.to_string());
        }
        let refs = fx.refs_snapshot();
        let log = fx.oplog();
        assert_eq!(fx.part(&fix("one")), SquashPartAnswer::NoSquashOut);
        assert_eq!(fx.refs_snapshot(), refs);
        assert_eq!(fx.oplog(), log);
    }
}

#[test]
fn squash_in_landing_is_refused_without_writes() {
    let fx = Fixture::new();
    let one = fx.commit(&fx.base, "one", "one\n", "one");
    fx.set_ref(ZONE_REF, &one);
    let squash = fx.squash();
    fx.set_ref("refs/heads/integration", &squash.commit.to_string());
    let state = format!("{{\"origin_at_start\":\"{}\",\"landings\":[{{\"change_id\":\"{}\",\"zone\":\"land\",\"squash\":\"{}\",\"integration\":\"{}\"}}]}}\n", fx.base, squash.change_id, squash.commit, squash.commit);
    let path = fx.repo.path.join(".git/wuji/landing.json");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, state).unwrap();
    let refs = fx.refs_snapshot();
    let log = fx.oplog();
    assert_eq!(fx.part(&fix("one")), SquashPartAnswer::Landing { commit: squash.commit, change_id: squash.change_id });
    assert_eq!(fx.refs_snapshot(), refs);
    assert_eq!(fx.oplog(), log);
}

#[test]
fn merge_in_zone_is_refused_without_writes() {
    let fx = Fixture::new();
    let one = fx.commit(&fx.base, "one", "one\n", "one");
    let other = fx.commit(&fx.base, "other", "other\n", "other");
    fx.git(&["checkout", "-q", "--detach", &one]);
    fx.git(&["merge", "--no-ff", "-q", "-m", "merge", &other]);
    let merge = fx.git(&["rev-parse", "HEAD"]);
    fx.set_ref(ZONE_REF, &merge);
    let refs = fx.refs_snapshot();
    let log = fx.oplog();
    assert_eq!(fx.part(&without(&["other"])), SquashPartAnswer::MergeInZone { commit: oid(&merge) });
    assert_eq!(fx.refs_snapshot(), refs);
    assert_eq!(fx.oplog(), log);
}

#[test]
fn fix_with_source_not_in_zone_is_refused_without_writes() {
    let fx = Fixture::new();
    let source = fx.commit(&fx.base, "source", "source\n", "source");
    fx.set_ref(ZONE_REF, &source);
    fx.squash();
    let other = fx.commit(&fx.base, "other", "other\n", "fix");
    fx.set_ref(ZONE_REF, &other);
    let refs = fx.refs_snapshot();
    let log = fx.oplog();
    assert_eq!(fx.part(&fix("fix")), SquashPartAnswer::SourceNotInZone { squash_of: oid(&source) });
    assert_eq!(fx.refs_snapshot(), refs);
    assert_eq!(fx.oplog(), log);
}
