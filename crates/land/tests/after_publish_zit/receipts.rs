use crate::fixture::{land_and_publish, made, refs, zone, Fixture, ACTOR, PUBLISHED};
use join::Receipts;
use land::{after_publish, after_publish_settling, squash_with_commit_hooks_settling, SquashAnswer, ZoneMove};
use std::path::{Path, PathBuf};

#[test]
fn after_publish_settles_each_zones_receipts() {
    for extra_conflict in [false, true] {
        let fx = Fixture::new();
        fx.join_onto(PUBLISHED, &fx.base, &[("a.txt", "origin\n"), ("receipts.lock", "origin\n")], "published");
        let tip = fx.join_onto(
            "b",
            &fx.base,
            &[
                ("a.txt", if extra_conflict { "zone\n" } else { "one\ntwo\nthree\n" }),
                ("receipts.lock", "zone\n"),
                ("b.txt", "b\n"),
            ],
            "zone",
        );
        let origin = fx.publish();
        let others = [zone("b", vec![])];
        if !extra_conflict {
            let old = after_publish(&fx.git, &refs(), &zone(PUBLISHED, vec![]), &others, ACTOR).unwrap();
            assert_eq!(old[1], ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(), commit: tip.clone(),
                files: vec![PathBuf::from("receipts.lock")] });
        }
        let matcher = |p: &Path| p == Path::new("receipts.lock");
        let moves: Vec<join::Settled<ZoneMove>> = after_publish_settling(
            &fx.git,
            &refs(),
            &zone(PUBLISHED, vec![]),
            &others,
            ACTOR,
            &Receipts(&matcher),
        )
        .unwrap();
        assert!(moves[0].settled.is_empty());
        assert_eq!(moves[1].settled, vec![PathBuf::from("receipts.lock")]);
        if extra_conflict {
            assert_eq!(moves[1].answer, ZoneMove::Conflicted { zone: "b".into(), tip: tip.clone(), commit: tip.clone(),
                files: vec![PathBuf::from("a.txt")] });
            assert_eq!(fx.branch("zone/b"), tip);
        } else {
            let answer: &ZoneMove = &moves[1].answer;
            let ZoneMove::Moved { ref zone, ref old, ref new, .. } = *answer else {
                panic!("expected move: {moves:?}")
            };
            assert_eq!((zone.as_str(), old), ("b", &tip));
            assert_eq!(fx.branch("zone/b"), *new);
            assert_eq!(fx.file(new, "receipts.lock"), "origin\n");
            assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![origin]);
        }
    }
}

#[test]
fn after_publish_settles_the_publishing_zones_later_join() {
    let fx = Fixture::new();
    fx.join_onto("b", &fx.base, &[("a.txt", "one\ntwo\nthree\n"), ("receipts.lock", "origin\n")], "b");
    land_and_publish(&fx, &made(&fx, "b"));
    let source = fx.join_onto(
        PUBLISHED,
        &fx.base,
        &[("a.txt", "one\nTWO\nthree\n"), ("p.txt", "published\n"), ("receipts.lock", "source\n")],
        "published",
    );
    let matcher = |p: &Path| p == Path::new("receipts.lock");
    let result = squash_with_commit_hooks_settling(&fx.git, &refs(), PUBLISHED, ACTOR, None, &Receipts(&matcher))
        .unwrap();
    assert_eq!(result.settled, vec![PathBuf::from("receipts.lock")]);
    let SquashAnswer::Made(squash) = result.answer else { panic!("expected squash: {:?}", result.answer) };
    let origin = land_and_publish(&fx, &squash);
    let later = fx.join_onto(
        PUBLISHED,
        &source,
        &[
            ("a.txt", "one\nTWO\nthree\n"),
            ("p.txt", "published\n"),
            ("receipts.lock", "later\n"),
            ("later.txt", "later\n"),
        ],
        "later",
    );
    let moves: Vec<join::Settled<ZoneMove>> = after_publish_settling(
        &fx.git,
        &refs(),
        &zone(PUBLISHED, vec![]),
        &[],
        ACTOR,
        &Receipts(&matcher),
    )
    .unwrap();
    assert_eq!(moves[0].settled, vec![PathBuf::from("receipts.lock")]);
    let answer: &ZoneMove = &moves[0].answer;
    let ZoneMove::Moved { ref old, ref new, .. } = *answer else { panic!("expected move: {moves:?}") };
    assert_eq!(old, &later);
    assert_eq!(fx.branch("zone/land"), *new);
    assert_eq!(fx.file(new, "receipts.lock"), "origin\n");
    assert_eq!(fx.git.commit_info(new).unwrap().parents, vec![origin]);
}
