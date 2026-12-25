// codechi:test rit
use crate::support::with_land_log;
use crate::land_restore::{batch_fixture::{Batch, ACTOR, IDS, INTEGRATION, MAIN}, owed_ops::{locked, raw, refs}, support::{require_publish_done, tree, REQUIRE_NONE}};
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{BatchBackOutAnswer, ChangeId, CommitFilesAnswer, Oid, OpPhase, OpRecord, OpResult, PublishAnswer, RefMove};
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

fn records(b: &Batch, kind: &str) -> Vec<OpRecord> {
    oplog::read_op_log_in(oplog_files::Files::at(&b.f.common).store()).unwrap().records.into_iter().filter(|r| r.kind == kind).collect()
}
fn assert_pair(pair: &[OpRecord], kind: &str, refname: &str, old: &Oid, new: &Oid, cid: &str) {
    assert_eq!(pair.len(), 2); assert!(!pair[0].op_id.is_empty()); assert_eq!(pair[0].op_id, pair[1].op_id);
    let key = if kind == "publish-push" { format!("publish-push:origin:{refname}:{old}:{new}") }
        else { format!("{kind}:{refname}:{old}:{new}:{}", pair[0].op_id) };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    for (r, (phase, result)) in pair.iter().zip([(OpPhase::Intent, None), (OpPhase::Done, Some(OpResult::Moved))]) {
        assert!(r.at > 0 && r.at <= now);
        assert_eq!(*r, OpRecord {
            op_id: pair[0].op_id.clone(), key: key.clone(), kind: kind.into(), actor: ACTOR.into(),
            reason: format!("{kind} {cid} moves {refname} from {old} to {new}"), at: r.at, phase,
            moves: vec![RefMove { refname: refname.into(), old: Some(old.clone()), new: new.clone() }], result,
        });
    }
}

#[test]
fn rit_landing_and_backing_out_one_or_two_members_log_the_tip_and_newest_change_id() {
    for count in [1, 2] {
        let mut b = Batch::new("second", "second"); for i in 0..count { b.land(i); }
        let lands = records(&b, "land"); assert_eq!(lands.len(), count * 2);
        for i in 0..count {
            let from = if i == 0 { &b.origin } else { &b.landed[i - 1] };
            assert_pair(&lands[i * 2..i * 2 + 2], "land", INTEGRATION, from, &b.landed[i], IDS[i]);
        }
        let before = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        assert_eq!(locked(&b.f, || with_land_log(&b.f.git, |log| land::back_out_batch(&b.f.git, log, &System, &refs(), ACTOR))), BatchBackOutAnswer::BackedOut {
            change_id: ChangeId::parse(IDS[count - 1]).unwrap(),
            change_ids: IDS[..count].iter().map(|id| ChangeId::parse(id).unwrap()).collect(),
        });
        let after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let back_out = records(&b, "land-back-out");
        assert_pair(&back_out, "land-back-out", INTEGRATION, &b.landed[count - 1], &b.origin, IDS[count - 1]);
        assert!(back_out.iter().all(|record| (before..=after).contains(&record.at)));
        assert_eq!(b.f.git.read_ref(INTEGRATION).unwrap(), Some(b.origin.clone())); assert!(!b.path.exists());
    }
}

#[test]
fn rit_publish_logs_each_member_cleanup_in_order_and_the_newest_id_on_push_and_origin() {
    let mut b = Batch::new("second", "second");
    let remote_path = b.f.git.repo().join("batch-remote.git");
    raw(&b.f, &["init", "--bare", "--quiet", remote_path.to_str().unwrap()]);
    raw(&b.f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
    raw(&b.f, &["push", "--quiet", "origin", &format!("{}:{MAIN}", b.origin)]);
    for (i, name) in ["refs/wuji/squash/core", "refs/wuji/squash/second"].iter().enumerate() {
        raw(&b.f, &["update-ref", name, b.squashes[i].commit.as_str()]); b.land(i);
    }
    assert_eq!(locked(&b.f, || with_land_log(&b.f.git, |log| land::publish_with_push_judged_recorded(&b.f.git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))).map(|judged| require_publish_done(judged).answer)), PublishAnswer::Published { origin: b.landed[1].clone() });
    let cleanups = records(&b, "publish-squash"); assert_eq!(cleanups.len(), 4);
    let zero = Oid::parse("0000000000000000000000000000000000000000").unwrap();
    for (i, name) in ["refs/wuji/squash/core", "refs/wuji/squash/second"].iter().enumerate() {
        assert_pair(&cleanups[i * 2..i * 2 + 2], "publish-squash", name, &b.squashes[i].commit, &zero, IDS[i]);
        assert_eq!(b.f.git.read_ref(name).unwrap(), None);
    }
    assert_pair(&records(&b, "publish-push"), "publish-push", MAIN, &b.origin, &b.landed[1], IDS[1]);
    assert_pair(&records(&b, "publish-origin"), "publish-origin", MAIN, &b.origin, &b.landed[1], IDS[1]);
    let marked = oplog::read_marked_log_in(oplog_files::Files::at(&b.f.common).store()).unwrap().records.into_iter()
        .filter(|m| m.record.kind == "publish-push").collect::<Vec<_>>();
    assert_eq!(marked.len(), 2); assert!(marked.iter().all(|m| m.remote.as_deref() == Some("origin")));
    let remote = gitio::Git::new(remote_path);
    assert_eq!(remote.read_ref(MAIN).unwrap(), Some(b.landed[1].clone()));
    assert_eq!(b.f.git.read_ref(MAIN).unwrap(), Some(b.landed[1].clone())); assert!(!b.path.exists());
}

#[test]
fn rit_commit_files_logs_the_named_git_commit_and_newest_batch_identity() {
    let mut b = Batch::new("second", "second"); b.land(0); b.land(1);
    raw(&b.f, &["checkout", "--quiet", "integration"]);
    fs::write(b.f.git.repo().join("file"), b"named content\n").unwrap();
    let tree = tree(b.f.git.repo(), b"named content\n");
    let answer = locked(&b.f, || with_land_log(&b.f.git, |log| land::commit_files_with_commit_hooks(&b.f.git, log, &snapshot::Snapshot::new(&b.f.git, log, &System, &System), &System, &refs(), &[PathBuf::from("file")], "batch named files\n", ACTOR)));
    let CommitFilesAnswer::Committed { commit } = answer else { panic!("expected Committed: {answer:?}") };
    let made = b.f.git.commit_info(&commit).unwrap();
    assert_eq!((made.tree, made.parents, made.message), (tree, vec![b.landed[1].clone()], "batch named files\n".to_string()));
    assert_pair(&records(&b, "land-commit-files"), "land-commit-files", INTEGRATION, &b.landed[1], &commit, IDS[1]);
    assert_eq!(b.f.git.read_ref(INTEGRATION).unwrap(), Some(commit.clone()));
    assert_eq!(with_land_log(&b.f.git, |log| land::read_landing_status(&b.f.git, log, &System, &refs())).unwrap().unwrap().integration, commit);
    assert_eq!(land::read_landing_batch(&b.f.git, &System).unwrap(), Some(b.members(2)));
    assert!(!fs::read_to_string(&b.path).unwrap().contains("\"pending\""));
}
