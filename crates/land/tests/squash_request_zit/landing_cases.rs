// codechi:test rit
use crate::fixture::*;
use join::Receipts;
use land::{after_hotfix_settling, after_publish_settling, read_landing_requests, squash_with_commit_hooks_settling,
    BatchLandAnswer, SquashAnswer, ZoneMove, ZoneRequests};
use std::path::Path;

#[test]
fn request_publishes_then_kept_zone_squash_lands_and_publishes() {
    let fx = Fixture::new();
    let joined = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    let zone_tip = fx.commit(&joined, &[("base", "base\n"), ("docs", "docs\n"), ("other", "other\n")], "other work", "other");
    fx.set_ref(ZONE_REF, &zone_tip);
    fx.set_ref(REQUEST_REF, &joined);
    let zone_squash = fx.zone_squash();
    let request_squash = fx.made();
    let prelude = fx.commit(&fx.base, &[("base", "base\n"), ("prelude", "prelude\n")], "prelude", "prelude");
    fx.set_ref("refs/heads/zone/prelude", &prelude);
    let SquashAnswer::Made(prelude_squash) = squash_with_commit_hooks_settling(&fx.git, &refs(), "prelude", ACTOR, None,
        &Receipts(&|_: &Path| false)).unwrap().answer else { panic!("expected prelude squash") };
    assert_eq!(fx.land(&prelude_squash), BatchLandAnswer::Landed { integration: prelude_squash.commit.clone() });
    let BatchLandAnswer::Landed { integration } = fx.land(&request_squash) else { panic!("request must land") };
    let info = fx.git.commit_info(&integration).unwrap();
    assert_eq!(info.parents, vec![prelude_squash.commit, request_squash.commit.clone()]);
    assert_eq!(info.message, format!("land {} (land/docs)\n", request_squash.change_id));
    assert_eq!(read_landing_requests(&fx.git).unwrap(), Some(vec![(request_squash.change_id.to_string(), "land".into(), "docs".into())]));
    let state = std::fs::read_to_string(fx.repo.path.join(".git/wuji/landing.json")).unwrap();
    assert!(state.contains(&format!("\"zone\":\"land\",\"request\":\"docs\",\"squash\":\"{}\"", request_squash.commit)));
    fx.publish(&integration);
    assert_eq!(fx.get(REQUEST_SQUASH_REF), None);
    assert_eq!(fx.get(SQUASH_REF), Some(zone_squash.commit.clone()));
    let zones = [ZoneRequests { zone: ZONE.into(), requests: vec![] }];
    let moved = after_hotfix_settling(&fx.git, &refs(), &zones, ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    let ZoneMove::Moved { old, new, .. } = &moved[0].answer else { panic!("zone must replay: {moved:?}") };
    assert_eq!(old, &zone_tip);
    assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![integration.clone()]);
    assert_eq!(fx.files(new), ["base", "docs", "other", "prelude"]);
    assert_eq!(fx.get(&format!("refs/wuji/replayed/land/{joined}")), Some(integration.clone()));
    assert_eq!(fx.get(&format!("refs/wuji/replayed/land/{zone_tip}")), Some(new.clone()));
    let replayed = new.clone();
    let BatchLandAnswer::Landed { integration: final_origin } = fx.land(&zone_squash) else { panic!("zone must land") };
    assert_eq!(fx.git.commit_info(&final_origin).unwrap().parents, vec![integration, zone_squash.commit.clone()]);
    fx.publish(&final_origin);
    let moved = after_publish_settling(&fx.git, &refs(), &zones[0], &[], ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(moved[0].answer, ZoneMove::Moved { zone: ZONE.into(), old: replayed, new: final_origin.clone(), rebase: vec![] });
    assert_eq!(fx.get(ZONE_REF), Some(final_origin));
    assert_eq!(fx.get(&format!("refs/wuji/replayed/land/{joined}")), None);
    assert_eq!(fx.get(&format!("refs/wuji/replayed/land/{zone_tip}")), None);
}

#[test]
fn request_and_zone_squashes_cannot_share_a_batch() {
    let fx = Fixture::new();
    let joined = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    fx.set_ref(ZONE_REF, &joined);
    fx.set_ref(REQUEST_REF, &joined);
    let zone_squash = fx.zone_squash();
    let request_squash = fx.made();
    assert_eq!(fx.land(&request_squash), BatchLandAnswer::Landed { integration: request_squash.commit.clone() });
    let refs = fx.snapshot();
    let log = fx.log();
    assert_eq!(fx.land(&zone_squash), BatchLandAnswer::ZoneInBatch { zone: ZONE.into(), change_id: request_squash.change_id });
    assert_eq!(fx.snapshot(), refs);
    assert_eq!(fx.log(), log);
}
