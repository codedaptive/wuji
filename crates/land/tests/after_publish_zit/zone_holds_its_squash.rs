// codechi:test zit
use crate::fixture::{commit, refs, set_ref, zone, ACTOR};
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::{after_publish_pausing, after_publish_settling};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::GitRefs;
use wuji_types::{AfterPublishError, MappedCommit, MappedReplay, Receipts, ReplayResult, Settled, ZoneMove};

fn moves_publisher(placement: &str, pausing: bool) {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, &[], "base\n");
    let source = commit(&git, std::slice::from_ref(&base), "source\n");
    let squash = commit(&git, std::slice::from_ref(&base),
        &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
    let origin1 = match placement {
        "merge_other_parent" => {
            let peer = commit(&git, std::slice::from_ref(&base), "peer\n");
            commit(&git, &[peer, squash], "publish\n")
        }
        "first_parent" => squash,
        _ => panic!("unknown placement {placement}"),
    };
    let origin2 = commit(&git, std::slice::from_ref(&origin1), "later\n");
    let b_tip = commit(&git, std::slice::from_ref(&base), "b work\n");
    let new_b = commit(&git, std::slice::from_ref(&origin2), "replayed b\n");
    set_ref(&git, "refs/heads/main", &origin2);
    set_ref(&git, "refs/heads/zone/land", &origin1);
    set_ref(&git, "refs/heads/zone/b", &b_tip);
    let record = format!("refs/wuji/replayed/land/{source}");
    set_ref(&git, &record, &origin1);
    let origin1_kept = origin1.clone();
    join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled {
        answer: MappedReplay {
            result: ReplayResult::Clean(new_b.clone()),
            mapped: vec![MappedCommit { source: b_tip.clone(), replayed: new_b.clone() }],
        },
        settled: vec![],
    })));
    let result = if pausing {
        let (moves, pauses) = after_publish_pausing(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
            ACTOR, &Receipts(&|_: &Path| false)).unwrap_or_else(|error| panic!("{placement}: {error:?}"));
        assert!(pauses.is_empty(), "{placement}");
        moves
    } else {
        after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
            ACTOR, &Receipts(&|_: &Path| false)).unwrap_or_else(|error| panic!("{placement}: {error:?}"))
    };
    assert_eq!(result.len(), 2, "{placement}");
    assert_eq!(result[0].answer, ZoneMove::Moved {
        zone: "land".into(), old: origin1, new: origin2.clone(), rebase: vec![],
    }, "{placement}");
    assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(origin2.clone()), "{placement}");
    assert_eq!(result[1].answer, ZoneMove::Moved {
        zone: "b".into(), old: b_tip, new: new_b.clone(), rebase: vec![],
    }, "{placement}");
    assert_eq!(git.read_ref("refs/heads/zone/b").unwrap(), Some(new_b), "{placement}");
    assert_eq!(join.calls(), vec![JoinCall::ReplayMapped {
        base, tip: "refs/heads/zone/b".into(), onto: origin2.clone(),
    }], "{placement}");
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin2), "{placement}");
    assert_eq!(git.read_ref(&record).unwrap(), Some(origin1_kept), "{placement}");
}

#[test]
fn after_publish_settling_moves_a_publisher_that_already_holds_its_squash() {
    for placement in ["merge_other_parent", "first_parent"] {
        moves_publisher(placement, false);
    }
}

#[test]
fn after_publish_pausing_moves_a_publisher_that_already_holds_its_squash() {
    for placement in ["merge_other_parent", "first_parent"] {
        moves_publisher(placement, true);
    }
}

#[test]
fn after_publish_refuses_a_publisher_with_no_squash_below_the_base() {
    for case in ["no_squash", "request_squash_only"] {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, &[], "base\n");
        let before_origin = if case == "request_squash_only" {
            let source = commit(&git, std::slice::from_ref(&base), "source\n");
            commit(&git, std::slice::from_ref(&base), &format!(
                "squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\nWuji-Squash-Request: r1\n"))
        } else {
            base.clone()
        };
        let origin1 = commit(&git, &[before_origin], "origin\n");
        let origin2 = commit(&git, std::slice::from_ref(&origin1), "later\n");
        let b_tip = commit(&git, std::slice::from_ref(&base), "b work\n");
        set_ref(&git, "refs/heads/main", &origin2);
        set_ref(&git, "refs/heads/zone/land", &origin1);
        set_ref(&git, "refs/heads/zone/b", &b_tip);
        let result = after_publish_settling(&git, &log, &join, &refs(), &zone("land"), &[zone("b")],
            ACTOR, &Receipts(&|_: &Path| false));
        assert!(matches!(result, Err(AfterPublishError::NoSquashOf { zone }) if zone == "land"), "{case}");
    }
}
