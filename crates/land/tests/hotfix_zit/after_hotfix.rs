// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::plain_git::{commit, tree};
use crate::require_none::REQUIRE_NONE;
use join::Receipts;
use land::{
    after_hotfix_settling, publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome, ZoneMove,
    ZoneRequests,
};
use std::path::{Path, PathBuf};

#[test]
fn after_hotfix_settles_receipts_per_zone() {
    for extra_conflict in [false, true] {
        let fx = Fixture::new();
        let zone_tip = commit(&fx.git, &tree(&fx.git, &[("a.txt", if extra_conflict { "zone\n" } else { "base\n" }),
            ("receipts.lock", "zone\n"), ("zone.txt", "zone\n")]), std::slice::from_ref(&fx.base), "zone\n");
        fx.set_ref("refs/heads/zone/land", &zone_tip);
        let hotfix = commit(&fx.git, &tree(&fx.git, &[("a.txt", "hotfix\n"), ("receipts.lock", "hotfix\n")]),
            std::slice::from_ref(&fx.base), "hotfix\n");
        record(&fx.git, "hotfix-proof", &hotfix);
        assert_eq!(
            publish_hotfix_recorded(
                &fx.git,
                &refs(),
                ACTOR,
                true,
                false,
                Some(&REQUIRE_NONE),
                Some(&hotfix_rule()),
                &hotfix,
            )
            .unwrap(),
            HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published {
                origin: hotfix.clone(),
                integration_followed: true,
                pushed: true,
            }))
        );
        let zones = [ZoneRequests { zone: "land".into(), requests: vec![] }];
        let matcher = |p: &Path| p == Path::new("receipts.lock");
        let moves: Vec<join::Settled<ZoneMove>> =
            after_hotfix_settling(&fx.git, &refs(), &zones, ACTOR, &Receipts(&matcher)).unwrap();
        assert_eq!(moves[0].settled, vec![PathBuf::from("receipts.lock")]);
        if extra_conflict {
            assert_eq!(moves[0].answer, ZoneMove::Conflicted { zone: "land".into(), tip: zone_tip.clone(),
                commit: zone_tip.clone(), files: vec![PathBuf::from("a.txt")] });
            assert_eq!(fx.branch("zone/land"), zone_tip);
        } else {
            let answer: &ZoneMove = &moves[0].answer;
            let ZoneMove::Moved { ref old, ref new, .. } = *answer else { panic!("expected move: {moves:?}") };
            assert_eq!(old, &zone_tip);
            assert_eq!(fx.branch("zone/land"), *new);
            assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![hotfix]);
        }
    }
}

#[test]
fn every_named_zone_is_replayed_or_current_on_the_new_origin() {
    let fx = Fixture::new();
    let zone_tip = commit(&fx.git, &tree(&fx.git, &[("a.txt", "base\n"), ("zone.txt", "zone\n")]),
        std::slice::from_ref(&fx.base), "zone work\n");
    fx.set_ref("refs/heads/zone/land", &zone_tip);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
    fx.set_ref("refs/heads/zone/current", &h);
    let zones = [ZoneRequests { zone: "land".into(), requests: vec![] }, ZoneRequests { zone: "current".into(), requests: vec![] }];
    let settled = after_hotfix_settling(&fx.git, &refs(), &zones, ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let moves: Vec<ZoneMove> = settled.into_iter().map(|moved| moved.answer).collect();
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
