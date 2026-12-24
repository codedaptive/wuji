// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, CHANGE, REQUEST_REF, SQUASH_REF, ZONE};
use crate::tree_with_files::tree_with_files;
use join_memory::JoinMemory;
use land::{squash_with_commit_hooks_settling, withdraw, withdraw_request, SquashAnswer, WithdrawAnswer, WithdrawError};
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitObjects, GitRefs, LogOps};
use wuji_types::{OpPhase, Receipts};

#[test]
fn withdraw_cases() {
    for case in ["withdrawn", "absent", "published", "landing", "earlier landing"] {
        let fx = Fixture::new(SQUASH_REF);
        let log = LogMemory::new(&fx.git);
        let fs = Memory::new();
        if case == "absent" {
            withdraw(&fx.git, &log, &fs, &refs(), ZONE, ACTOR).unwrap();
        }
        let mut origin = fx.base.clone();
        if case == "published" {
            origin = fx.child(&fx.squash, "published\n");
            fx.set_ref("refs/heads/main", &origin);
        }
        if case == "landing" || case == "earlier landing" {
            let newest = if case == "landing" { fx.squash.clone() } else { fx.child(&fx.squash, "newest\n") };
            fx.set_ref("refs/heads/integration", &newest);
            let first = format!("{{\"change_id\":\"{CHANGE}\",\"zone\":\"land\",\"squash\":\"{}\",\"integration\":\"{}\"}}", fx.squash, fx.squash);
            let members = if case == "landing" { first } else {
                format!("{first},{{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"other\",\"squash\":\"{newest}\",\"integration\":\"{newest}\"}}")
            };
            let state = format!("{{\"origin_at_start\":\"{}\",\"landings\":[{members}]}}\n", fx.base);
            fs.write_whole(Path::new("/repo/.git/wuji/landing.json"), state.as_bytes()).unwrap();
        }
        let refs_before = fx.git.list_refs("refs/").unwrap();
        let log_before = log.read_op_log().unwrap().records;
        let state_before = fs.read(Path::new("/repo/.git/wuji/landing.json")).unwrap();
        let result = withdraw(&fx.git, &log, &fs, &refs(), ZONE, ACTOR);
        match case {
            "withdrawn" => {
                assert_eq!(result.unwrap(), WithdrawAnswer::Withdrawn { commit: fx.squash.clone(), change_id: Some(fx.change.clone()) }, "{case}");
                assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), None, "{case}");
                let records = log.read_op_log().unwrap().records;
                assert_eq!(records.last().unwrap().kind, "land-withdraw", "{case}");
                assert_eq!(records.last().unwrap().phase, OpPhase::Done, "{case}");
                assert_eq!(records.last().unwrap().actor, ACTOR, "{case}");
                let remaining: Vec<_> = refs_before.iter().filter(|(_, name)| name != SQUASH_REF).cloned().collect();
                assert_eq!(fx.git.list_refs("refs/").unwrap(), remaining, "{case}");
            }
            "absent" => assert_eq!(result.unwrap(), WithdrawAnswer::Absent, "{case}"),
            "published" => assert!(matches!(result, Err(WithdrawError::Published { zone, commit, origin: actual }) if zone == ZONE && commit == fx.squash && actual == origin), "{case}"),
            _ => assert!(matches!(result, Err(WithdrawError::Landing { zone, commit, change_id }) if zone == ZONE && commit == fx.squash && change_id == fx.change), "{case}"),
        }
        assert_eq!(fs.read(Path::new("/repo/.git/wuji/landing.json")).unwrap(), state_before, "{case}");
        if case != "withdrawn" {
            assert_eq!(fx.git.list_refs("refs/").unwrap(), refs_before, "{case}");
            assert_eq!(log.read_op_log().unwrap().records, log_before, "{case}");
        }
    }
}

#[test]
fn withdraw_request_cases() {
    for case in ["withdrawn", "absent", "published", "landing"] {
        let fx = Fixture::new(REQUEST_REF);
        let log = LogMemory::new(&fx.git);
        let fs = Memory::new();
        fx.set_ref(SQUASH_REF, &fx.squash);
        if case == "absent" {
            withdraw_request(&fx.git, &log, &fs, &refs(), ZONE, "r1", ACTOR).unwrap();
        }
        let mut origin = fx.base.clone();
        if case == "published" {
            origin = fx.child(&fx.squash, "published\n");
            fx.set_ref("refs/heads/main", &origin);
        }
        if case == "landing" {
            fx.set_ref("refs/heads/integration", &fx.squash);
            let state = format!("{{\"origin_at_start\":\"{}\",\"landings\":[{{\"change_id\":\"{CHANGE}\",\"zone\":\"land\",\"request\":\"r1\",\"squash\":\"{}\",\"integration\":\"{}\"}}]}}\n", fx.base, fx.squash, fx.squash);
            fs.write_whole(Path::new("/repo/.git/wuji/landing.json"), state.as_bytes()).unwrap();
        }
        let before = fx.git.list_refs("refs/").unwrap();
        let records = log.read_op_log().unwrap().records;
        let result = withdraw_request(&fx.git, &log, &fs, &refs(), ZONE, "r1", ACTOR);
        match case {
            "withdrawn" => {
                assert_eq!(result.unwrap(), WithdrawAnswer::Withdrawn { commit: fx.squash.clone(), change_id: Some(fx.change.clone()) }, "{case}");
                assert_eq!(fx.git.read_ref(REQUEST_REF).unwrap(), None, "{case}");
                assert_eq!(log.read_op_log().unwrap().records.last().unwrap().kind, "land-withdraw", "{case}");
                let remaining: Vec<_> = before.iter().filter(|(_, name)| name != REQUEST_REF).cloned().collect();
                assert_eq!(fx.git.list_refs("refs/").unwrap(), remaining, "{case}");
            }
            "absent" => assert_eq!(result.unwrap(), WithdrawAnswer::Absent, "{case}"),
            "published" => assert!(matches!(result, Err(WithdrawError::Published { zone, commit, origin: actual }) if zone == ZONE && commit == fx.squash && actual == origin), "{case}"),
            _ => assert!(matches!(result, Err(WithdrawError::Landing { zone, commit, change_id }) if zone == ZONE && commit == fx.squash && change_id == fx.change), "{case}"),
        }
        assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(fx.squash.clone()), "{case}");
        if case != "withdrawn" {
            assert_eq!(fx.git.list_refs("refs/").unwrap(), before, "{case}");
            assert_eq!(log.read_op_log().unwrap().records, records, "{case}");
        }
    }
}

#[test]
fn squash_after_withdraw_draws_a_new_change_id() {
    let fx = Fixture::new(SQUASH_REF);
    let log = LogMemory::new(&fx.git);
    let fs = Memory::new();
    let join = JoinMemory::new(&fx.git);
    let tree = fx.git.tree_of(&fx.base).unwrap();
    let blob = fx.git.write_blob(b"zone\n").unwrap();
    let tree = tree_with_files(&fx.git, &tree, &[("zone".into(), blob)]);
    let source = fx.git.commit_tree(&tree, &[fx.base.clone()], "zone\n\nWuji-Request: r1\n", None, None).unwrap();
    fx.set_ref("refs/heads/zone/land", &source);
    withdraw(&fx.git, &log, &fs, &refs(), ZONE, ACTOR).unwrap();
    let receipts = Receipts(&|_: &Path| false);
    let first = match squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &receipts).unwrap().answer {
        SquashAnswer::Made(squash) => squash,
        other => panic!("expected Made, got {other:?}"),
    };
    withdraw(&fx.git, &log, &fs, &refs(), ZONE, ACTOR).unwrap();
    let second = match squash_with_commit_hooks_settling(&fx.git, &log, &join, &refs(), ZONE, ACTOR, None, &receipts).unwrap().answer {
        SquashAnswer::Made(squash) => squash,
        other => panic!("expected Made, got {other:?}"),
    };
    assert_ne!(second.change_id, first.change_id);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(second.commit));
}
