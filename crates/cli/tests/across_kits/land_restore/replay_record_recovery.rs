// codechi:test rit
use crate::support::with_land_log;
use wuji_system::System;
use crate::land_restore::{owed_ops::{locked, raw, refs}, support::{commit, git_oid, git_out, require_evidence_done, require_publish_done, Fixture, REQUIRE_NONE}};
use gitio::Git;
use std::path::Path;
use wuji_types::OpCaller;
use wuji_api::LogOps;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{
    ApplyOutcome, BatchLandAnswer, Oid, OpPhase, OpRecord, PublishAnswer, Receipts, RefMove, Squash, SquashAnswer,
    ZoneMove, ZoneRequests,
};

const ACTOR: &str = "land-rit-4";
const ZONE: &str = "refs/heads/zone/core";
const MAIN: &str = "refs/heads/main";
const ZERO: &str = "0000000000000000000000000000000000000000";

struct Consumed {
    f: Fixture,
    remote: Git,
    origin: Oid,
    replayed: Oid,
    record: String,
    replay_op: String,
}

fn made(f: &Fixture, zone: &str) -> Squash {
    let answer = locked(f, || with_land_log(&f.git, |log| land::squash_with_commit_hooks_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &refs(), zone, ACTOR, None, &Receipts(&|_: &Path| false))).map(|settled| settled.answer));
    let SquashAnswer::Made(squash) = answer else { panic!("fixture must squash {zone}: {answer:?}") };
    squash
}

fn published(f: &Fixture, squash: &Squash) -> Oid {
    let answer = locked(f, || with_land_log(&f.git, |log| land::land_batch_checked_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &System, &refs(), squash, ACTOR, Some(&REQUIRE_NONE), &Receipts(&|_: &Path| false))).map(require_evidence_done));
    let BatchLandAnswer::Landed { integration } = answer else { panic!("fixture must land: {answer:?}") };
    assert_eq!(locked(f, || with_land_log(&f.git, |log| land::publish_with_push_judged_recorded(&f.git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))).map(|judged| require_publish_done(judged).answer)), PublishAnswer::Published { origin: integration.clone() });
    integration
}

fn done_after_publish(f: &Fixture) -> Vec<OpRecord> {
    oplog::read_op_log_in(oplog_files::Files::at(&f.common).store()).unwrap().records.into_iter()
        .filter(|r| r.kind == "after-publish" && r.phase == OpPhase::Done).collect()
}

fn zone(name: &str) -> ZoneRequests { ZoneRequests { zone: name.into(), requests: vec![] } }

impl Consumed {
    fn new() -> Self {
        let f = Fixture::new(); let base = f.git.read_ref(MAIN).unwrap().unwrap();
        let remote_path = f.git.repo().join("rit4-origin.git");
        raw(&f, &["init", "--bare", "--quiet", "--object-format=sha1", remote_path.to_str().unwrap()]);
        raw(&f, &["remote", "add", "origin", remote_path.to_str().unwrap()]);
        raw(&f, &["push", "--quiet", "origin", &format!("{base}:{MAIN}")]);
        let remote = Git::new(remote_path);
        let at = f.git.repo();
        let mut listing = git_out(at, &["ls-tree", base.as_str()], None);
        let blob = git_oid(at, &["hash-object", "-w", "--stdin"], Some(b"peer work\n"));
        listing.extend_from_slice(format!("100644 blob {blob}\tpeer\n").as_bytes());
        let b = commit(at, &git_oid(at, &["mktree"], Some(&listing)), &[base], "peer work\n");
        raw(&f, &["update-ref", "refs/heads/zone/b", b.as_str()]);
        let kept = made(&f, "core");
        let b_origin = published(&f, &made(&f, "b"));
        let moved = locked(&f, || with_land_log(&f.git, |log| land::after_publish_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &refs(), &zone("b"), &[zone("core")], ACTOR, &Receipts(&|_: &Path| false))).map(|moves| moves.into_iter().map(|settled| settled.answer).collect::<Vec<_>>()));
        let [ZoneMove::Moved { old: b_old, new: b_new, .. }, ZoneMove::Moved { zone: name, old, new, rebase }] = moved.as_slice() else {
            panic!("b advances and core replays: {moved:?}");
        };
        assert_eq!((b_old, b_new), (&b, &b_origin));
        assert_eq!((name.as_str(), old, rebase), ("core", &f.source, &vec![]));
        let replayed = new.clone();
        assert_eq!(f.git.commit_info(&replayed).unwrap().parents, vec![b_origin.clone()]);
        for (path, bytes) in [("file", b"zone change\n".as_slice()), ("peer", b"peer work\n".as_slice())] {
            assert_eq!(git_out(at, &["cat-file", "blob", &format!("{replayed}:{path}")], None), bytes);
        }
        let record = format!("refs/wuji/replayed/core/{}", f.source);
        assert_eq!(f.git.read_ref(&record).unwrap(), Some(replayed.clone()));
        let replay_op = done_after_publish(&f).last().unwrap().op_id.clone();
        let origin = published(&f, &kept);
        assert_eq!(f.git.commit_info(&origin).unwrap().parents, vec![b_origin, kept.commit]);
        let before = done_after_publish(&f);
        assert_eq!(locked(&f, || with_land_log(&f.git, |log| land::after_publish_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &refs(), &zone("core"), &[], ACTOR, &Receipts(&|_: &Path| false))).map(|moves| moves.into_iter().map(|settled| settled.answer).collect::<Vec<_>>())),
            vec![ZoneMove::Moved { zone: "core".into(), old: replayed.clone(), new: origin.clone(), rebase: vec![] }]);
        let after = done_after_publish(&f); assert_eq!(after.len(), before.len() + 1);
        assert_eq!(after.last().unwrap().moves, vec![
            RefMove { refname: ZONE.into(), old: Some(replayed.clone()), new: origin.clone() },
            RefMove { refname: record.clone(), old: Some(replayed.clone()), new: Oid::parse(ZERO).unwrap() },
        ]);
        assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(origin.clone()));
        assert_eq!(f.git.read_ref(&record).unwrap(), None);
        let consumed = Self { f, remote, origin, replayed, record, replay_op };
        consumed.origin_unchanged(); consumed
    }

    fn origin_unchanged(&self) {
        assert_eq!(self.f.git.read_ref(MAIN).unwrap(), Some(self.origin.clone()));
        assert_eq!(self.f.git.read_ref("refs/heads/integration").unwrap(), Some(self.origin.clone()));
        assert_eq!(self.remote.read_ref(MAIN).unwrap(), Some(self.origin.clone()));
    }

    fn restored(&self, outcome: ApplyOutcome, kind: &str) {
        let ApplyOutcome::Done(done) = outcome else { panic!("fresh {kind} must run: {outcome:?}") };
        assert_eq!(done.kind, kind); assert_eq!(done.phase, OpPhase::Done);
        assert_eq!(done.moves, vec![
            RefMove { refname: ZONE.into(), old: Some(self.origin.clone()), new: self.replayed.clone() },
            RefMove { refname: self.record.clone(), old: None, new: self.replayed.clone() },
        ]);
        assert_eq!(self.f.git.read_ref(ZONE).unwrap(), Some(self.replayed.clone()));
        assert_eq!(self.f.git.read_ref(&self.record).unwrap(), Some(self.replayed.clone()));
        self.origin_unchanged();
    }
}

fn caller(kind: &str) -> OpCaller {
    OpCaller { key: format!("rit4-{kind}-consumed-record"), actor: ACTOR.into(), reason: "recover consumed replay record".into() }
}

#[test]
fn rit_after_publish_consumed_record_and_zone_are_restored_by_oplog_undo() {
    let p = Consumed::new();
    let answer = locked(&p.f, || oplog::Log::new(&p.f.git, oplog_files::Files::at(&p.f.common).store()).undo(&[ZONE.into()], &caller("undo"), &[]));
    p.restored(answer, "undo");
}

#[test]
fn rit_after_publish_consumed_record_and_zone_are_restored_to_the_replay_op() {
    let p = Consumed::new();
    let answer = locked(&p.f, || oplog::Log::new(&p.f.git, oplog_files::Files::at(&p.f.common).store()).restore(&p.replay_op, &[ZONE.into(), p.record.clone()], &caller("restore"), &[]));
    p.restored(answer, "restore");
}
