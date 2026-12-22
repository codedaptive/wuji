// codechi:test zit
use crate::fixture::{Fixture, REQUEST, REQUEST_REF, ZONE_REF};
use land::{SquashAnswer, SquashRequestAnswer};

#[test]
fn request_squash_excludes_origin_commits_from_the_request_range() {
    let fx = Fixture::new();
    let z0 = fx.commit(&fx.base, &[("base", "base\n"), ("zone0", "z0\n")], "z0", "other");
    let d1 = fx.commit(&fx.base, &[("base", "base\n"), ("dev1", "d1\n")], "d1", "develop1");
    let d2 = fx.commit(&d1, &[("base", "base\n"), ("dev1", "d1\n"), ("dev2", "d2\n")], "d2", "develop2");
    let c1 = fx.commit(&d2, &[("base", "base\n"), ("dev1", "d1\n"), ("dev2", "d2\n"), ("own1", "c1\n")], "c1", REQUEST);
    let c2 = fx.commit(&c1, &[("base", "base\n"), ("dev1", "d1\n"), ("dev2", "d2\n"), ("own1", "c1\n"), ("own2", "c2\n")], "c2", REQUEST);
    let z1 = fx.commit(&z0, &[("base", "base\n"), ("zone0", "z0\n"), ("zone1", "z1\n")], "z1", "other");
    fx.set_ref("refs/heads/main", &d2);
    fx.set_ref(ZONE_REF, &z1);
    fx.set_ref(REQUEST_REF, &c2);

    let squashed = match fx.request_squash_from(&z0) {
        SquashRequestAnswer::Squashed(SquashAnswer::Made(s)) => s,
        other => panic!("expected Squashed(Made), got {other:?}"),
    };
    assert_eq!(squashed.source, c2);
    assert_eq!(fx.files(&squashed.commit), ["base", "dev1", "dev2", "own1", "own2"]);
    let info = fx.git.commit_info(&squashed.commit).unwrap();
    assert_eq!(info.parents, vec![d2]);
    assert_eq!(info.message.lines().filter(|line| line.starts_with("- docs:")).collect::<Vec<_>>(), ["- docs: c1; c2"]);
}
