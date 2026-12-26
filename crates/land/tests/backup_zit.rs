// codechi:test zit
use git_memory::GitMemory;
use land::{backup, restore_backup};
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{
    open_marked_intents, Backup, BackupError, LandRefs, Oid, Op, OpPhase, OpResult, RefMove, RefUpdate,
    RemoteIntentOutcome, Restored, UpdateRefsOutcome,
};

const ACTOR: &str = "zit@backup";
const ZONE: &str = "refs/heads/zone/a";
const REQ: &str = "refs/heads/req/land/r1";
const SNAP: &str = "refs/wuji/snap/s1";
const SQUASH: &str = "refs/wuji/squash/land";
const REQUEST: &str = "refs/wuji/request-squash/land/docs";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn commit(git: &GitMemory, message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, &[], message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, new: &Oid) {
    let update = RefUpdate { refname: name.into(), new: new.clone(), old: git.read_ref(name).unwrap() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

fn delete(git: &GitMemory, name: &str) {
    set(git, name, &Oid::parse("0000000000000000000000000000000000000000").unwrap());
}

fn populated(git: &GitMemory) -> Vec<(&'static str, Oid)> {
    [ZONE, REQ, SNAP, SQUASH, REQUEST].into_iter().map(|name| {
        let id = commit(git, name);
        set(git, name, &id);
        (name, id)
    }).collect()
}

fn backup_name(name: &str) -> String {
    format!("refs/wuji-backup/memory/{}", name.strip_prefix("refs/").unwrap())
}

fn remote_and_work() -> (GitMemory, GitMemory) {
    let work = GitMemory::new("/work");
    let remote = GitMemory::new("/remote");
    work.add_remote("origin", &remote);
    (work, remote)
}

#[test]
fn backup_pushes_changes_deletions_and_preserves_other_namespaces() {
    let (work, remote) = remote_and_work();
    let log = LogMemory::new(&work);
    let made = populated(&work);
    let outside = commit(&work, "outside");
    set(&work, "refs/heads/main", &outside);
    set(&work, "refs/heads/zones/x", &outside);
    let foreign = commit(&remote, "foreign");
    for name in ["refs/wuji-backup/other/heads/zone/a", "refs/wuji-backup/memory/heads/main", "refs/heads/main",
        "refs/wuji-backup/memory0/heads/zone/a", "refs/wuji-backup/memory0/heads/zone/gone",
        "refs/wuji-backup/memory/tags/v1"] {
        set(&remote, name, &foreign);
    }
    let first = backup(&work, &log, &refs(), ACTOR).unwrap();
    assert_eq!(first.pushed, vec![ZONE, REQ, SNAP, SQUASH, REQUEST]);
    assert!(first.unchanged.is_empty());
    for (name, id) in &made { assert_eq!(remote.read_ref(&backup_name(name)).unwrap(), Some(id.clone())); }
    let before = log.read_marked_log().unwrap().records;
    assert_eq!(before.iter().map(|r| r.record.phase).collect::<Vec<_>>(), vec![OpPhase::Intent, OpPhase::Done]);
    assert_eq!(before[0].record.op_id, before[1].record.op_id);
    assert_eq!(before[0].record.actor, ACTOR);
    let again = backup(&work, &log, &refs(), ACTOR).unwrap();
    assert_eq!(again, Backup { pushed: vec![], unchanged: vec![ZONE.into(), REQ.into(), SNAP.into(), SQUASH.into(), REQUEST.into()] });
    assert_eq!(log.read_marked_log().unwrap().records, before);
    let moved = commit(&work, "moved");
    set(&work, ZONE, &moved);
    delete(&work, REQ);
    let changed = backup(&work, &log, &refs(), ACTOR).unwrap();
    assert_eq!(changed.pushed, vec![ZONE, REQ]);
    assert_eq!(remote.read_ref(&backup_name(ZONE)).unwrap(), Some(moved));
    assert_eq!(remote.read_ref(&backup_name(REQ)).unwrap(), None);
    for name in ["refs/wuji-backup/other/heads/zone/a", "refs/wuji-backup/memory/heads/main", "refs/heads/main",
        "refs/wuji-backup/memory0/heads/zone/a", "refs/wuji-backup/memory0/heads/zone/gone",
        "refs/wuji-backup/memory/tags/v1"] {
        assert_eq!(remote.read_ref(name).unwrap(), Some(foreign.clone()));
    }
    assert_eq!(work.read_ref("refs/heads/zones/x").unwrap(), Some(outside));
    assert_eq!(remote.read_ref("refs/wuji-backup/memory/heads/zones/x").unwrap(), None);
}

#[test]
fn restore_backup_refuses_a_host_with_a_slash() {
    let (work, remote) = remote_and_work();
    let log = LogMemory::new(&work);
    for (name, id) in populated(&remote) {
        set(&remote, &format!("refs/wuji-backup/a/b/{}", name.strip_prefix("refs/").unwrap()), &id);
    }
    let before = work.list_refs("refs/").unwrap();
    let result = restore_backup(&work, &log, &refs(), "a/b", ACTOR);
    assert!(matches!(result, Err(BackupError::BadHost(ref host)) if host == "a/b"), "{result:?}");
    assert_eq!(work.list_refs("refs/").unwrap(), before);
    for name in [ZONE, REQ, SNAP, SQUASH, REQUEST] {
        assert_eq!(work.read_ref(name).unwrap(), None, "{name}");
    }
    assert!(log.read_op_log().unwrap().records.is_empty());
}

#[test]
fn restore_backup_creates_missing_refs_and_leaves_existing_refs_untouched() {
    let (work, remote) = remote_and_work();
    let log = LogMemory::new(&work);
    let made = populated(&work);
    backup(&work, &log, &refs(), ACTOR).unwrap();
    let empty = GitMemory::new("/empty");
    empty.add_remote("origin", &remote);
    let empty_log = LogMemory::new(&empty);
    assert_eq!(restore_backup(&empty, &empty_log, &refs(), "memory", ACTOR).unwrap(), vec![
        Restored::Created { refname: REQ.into(), oid: made[1].1.clone() },
        Restored::Created { refname: ZONE.into(), oid: made[0].1.clone() },
        Restored::Created { refname: REQUEST.into(), oid: made[4].1.clone() },
        Restored::Created { refname: SNAP.into(), oid: made[2].1.clone() },
        Restored::Created { refname: SQUASH.into(), oid: made[3].1.clone() },
    ]);
    for (name, id) in &made { assert_eq!(empty.read_ref(name).unwrap(), Some(id.clone())); }
    let fresh = GitMemory::new("/fresh");
    fresh.add_remote("origin", &remote);
    let fresh_log = LogMemory::new(&fresh);
    let other = commit(&fresh, "different");
    set(&fresh, ZONE, &other);
    set(&fresh, SNAP, &commit(&fresh, SNAP));
    let restored = restore_backup(&fresh, &fresh_log, &refs(), "memory", ACTOR).unwrap();
    assert_eq!(restored, vec![
        Restored::Created { refname: REQ.into(), oid: made[1].1.clone() },
        Restored::Differs { refname: ZONE.into(), local: other.clone(), backup: made[0].1.clone() },
        Restored::Created { refname: REQUEST.into(), oid: made[4].1.clone() },
        Restored::Same { refname: SNAP.into() },
        Restored::Created { refname: SQUASH.into(), oid: made[3].1.clone() },
    ]);
    assert_eq!(fresh.read_ref(ZONE).unwrap(), Some(other));
    for index in [1, 2, 3, 4] { assert_eq!(fresh.read_ref(made[index].0).unwrap(), Some(made[index].1.clone())); }
    assert!(restore_backup(&fresh, &fresh_log, &refs(), "other", ACTOR).unwrap().is_empty());
}

#[test]
fn backup_lists_new_refs_before_deleted_refs() {
    let (work, _remote) = remote_and_work();
    let log = LogMemory::new(&work);
    for name in ["refs/heads/zone/b", "refs/heads/req/land/r2"] {
        set(&work, name, &commit(&work, name));
    }
    backup(&work, &log, &refs(), ACTOR).unwrap();
    delete(&work, "refs/heads/zone/b");
    delete(&work, "refs/heads/req/land/r2");
    populated(&work);
    assert_eq!(backup(&work, &log, &refs(), ACTOR).unwrap().pushed,
        vec![ZONE, REQ, SNAP, SQUASH, REQUEST, "refs/heads/req/land/r2", "refs/heads/zone/b"]);
}

#[test]
fn restore_backup_ignores_unmapped_and_other_host_refs() {
    let (work, remote) = remote_and_work();
    let log = LogMemory::new(&work);
    let id = commit(&remote, "stray");
    for name in ["refs/wuji-backup/memory/heads/main", "refs/wuji-backup/memory/tags/v1",
        "refs/wuji-backup/memory0/heads/zone/c", "refs/wuji-backup/other/heads/zone/b",
        "refs/heads/main", "refs/heads/zone/a"] {
        set(&remote, name, &id);
    }
    assert!(restore_backup(&work, &log, &refs(), "memory", ACTOR).unwrap().is_empty());
    for name in ["refs/heads/main", "refs/heads/zone/a", "refs/heads/zone/b", "refs/heads/zone/c", "refs/tags/v1"] {
        assert_eq!(work.read_ref(name).unwrap(), None);
    }
}

#[test]
fn backup_closes_a_leftover_intent_before_the_next_push() {
    let (work, remote) = remote_and_work();
    let log = LogMemory::new(&work);
    let made = populated(&work);
    backup(&work, &log, &refs(), ACTOR).unwrap();
    let name = backup_name(ZONE);
    let op_id = log.new_op_id();
    let op = Op { key: format!("land-backup:memory:{op_id}"), op_id, kind: "land-backup".into(),
        actor: ACTOR.into(), reason: "interrupted backup".into(), at: log.unix_now(),
        moves: vec![RefMove { refname: name.clone(), old: None, new: made[0].1.clone() }] };
    assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
    let next = commit(&work, "next zone");
    set(&work, ZONE, &next);
    delete(&work, REQ);
    assert_eq!(backup(&work, &log, &refs(), ACTOR).unwrap().pushed, vec![ZONE, REQ]);
    assert_eq!(remote.read_ref(&name).unwrap(), Some(next));
    let records = log.read_marked_log().unwrap().records;
    let close = records.iter().position(|r| r.record.op_id == op.op_id && r.record.phase == OpPhase::Done).unwrap();
    let next_intent = records.iter().position(|r| r.record.op_id != op.op_id && r.record.phase == OpPhase::Intent
        && r.record.moves.iter().any(|m| m.refname == name && m.old == Some(made[0].1.clone()))).unwrap();
    assert!(close < next_intent);
}

#[test]
fn backup_settles_leftover_intents_before_planning() {
    for (matches_remote, expected_phase) in [(true, OpPhase::Done), (false, OpPhase::Failed)] {
        let (work, remote) = remote_and_work();
        let log = LogMemory::new(&work);
        let made = populated(&work);
        backup(&work, &log, &refs(), ACTOR).unwrap();
        let desired = if matches_remote { made[0].1.clone() } else { commit(&work, "unreached") };
        let name = backup_name(ZONE);
        let gone = backup_name("refs/heads/zone/gone");
        let op_id = log.new_op_id();
        let op = Op { key: format!("land-backup:memory:{op_id}"), op_id, kind: "land-backup".into(),
            actor: ACTOR.into(), reason: "interrupted backup".into(), at: log.unix_now(),
            moves: vec![RefMove { refname: name.clone(), old: None, new: desired },
                RefMove { refname: gone.clone(), old: None, new: if matches_remote {
                    Oid::parse("0000000000000000000000000000000000000000").unwrap()
                } else { commit(&work, "unwanted") } }] };
        assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
        log.recover().unwrap();
        assert!(open_marked_intents(&log.read_marked_log().unwrap().records).iter().any(|r| r.record.op_id == op.op_id));
        let next = if matches_remote { made[0].1.clone() } else { commit(&work, "next zone") };
        if !matches_remote { set(&work, ZONE, &next); }
        let pushed = backup(&work, &log, &refs(), ACTOR).unwrap().pushed;
        assert_eq!(pushed, if matches_remote { vec![] } else { vec![ZONE] });
        let records = log.read_marked_log().unwrap().records;
        let closes: Vec<_> = records.iter().filter(|r| r.record.op_id == op.op_id && r.record.phase != OpPhase::Intent).collect();
        assert_eq!(closes.len(), 1);
        assert_eq!(closes[0].record.phase, expected_phase);
        let expected = if matches_remote { OpResult::Moved } else {
            OpResult::NotMoved { refs: vec![(name, Some(made[0].1.clone())), (gone, None)] }
        };
        assert_eq!(closes[0].record.result, Some(expected));
        assert_eq!(closes[0].remote.as_deref(), Some("origin"));
        assert_eq!(remote.read_ref(&backup_name(ZONE)).unwrap(), Some(next));
        assert!(!open_marked_intents(&records).iter().any(|r| r.record.op_id == op.op_id));
    }
}
