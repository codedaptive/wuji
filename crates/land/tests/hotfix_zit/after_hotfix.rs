use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::plain_git::{commit, tree};
use crate::require_none::REQUIRE_NONE;
use land::{after_hotfix, publish_hotfix_checked, CheckedPublish, HotfixOutcome, ZoneMove, ZoneRequests};

#[test]
fn every_named_zone_is_replayed_or_current_on_the_new_origin() {
    let fx = Fixture::new();
    let zone_tip = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("zone.txt", "zone\n")]),
        std::slice::from_ref(&fx.base), "zone work\n");
    fx.set_ref("refs/heads/zone/land", &zone_tip);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    assert_eq!(publish_hotfix_checked(&fx.git, &refs(), ACTOR, true, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true }));
    fx.set_ref("refs/heads/zone/current", &h);
    let zones = [ZoneRequests { zone: "land".into(), requests: vec![] }, ZoneRequests { zone: "current".into(), requests: vec![] }];
    let moves: Vec<ZoneMove> = after_hotfix(&fx.git, &refs(), &zones, ACTOR).unwrap();
    assert_eq!(moves.len(), 2);
    let ZoneMove::Moved { zone, old, new, rebase } = &moves[0] else {
        panic!("expected replayed zone: {moves:?}");
    };
    assert_eq!((zone.as_str(), old, rebase), ("land", &zone_tip, &vec![]));
    assert_eq!(moves[1], ZoneMove::Current { zone: "current".into(), tip: h.clone() });
    assert_eq!(fx.branch("zone/land"), *new);
    assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![h.clone()]);
    assert_eq!(fx.git.read_ref(&format!("refs/wuji/replayed/land/{zone_tip}")).unwrap(), Some(new.clone()));
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.remote_main(), h);
}
