// codechi:test zit
use crate::fixture::{commit, hotfix_rule, record, refs, Fixture, ACTOR, NOT_GUARDED, SQUASH_REF};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{
    CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, OpPhase, PushLease, PushOutcome, PushRef, RefMove,
};

fn moved_remote(evidenced: bool) {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let squash = fx.landed();
    let state = fx.landing();
    let h = fx.hotfix();
    record(&fx.git, &log, "hotfix-proof", &h);
    let other = git_memory::GitMemory::new(if cfg!(windows) { r"C:\other" } else { "/other" });
    other.add_remote("origin", &fx.remote);
    other.fetch_ref("origin", "refs/heads/main", "refs/heads/main").unwrap();
    let other_log = LogMemory::new(&other);
    let f = commit(&other, &[("a.txt", "base\n"), ("other.txt", "other\n")], std::slice::from_ref(&fx.base), "other\n");
    let evidence_ref = format!("refs/wuji/evidence/{f}/hotfix-proof");
    let record_id = if evidenced { Some(record(&other, &other_log, "hotfix-proof", &f)) } else { None };
    let mut pushes = vec![PushRef { refname: "refs/heads/main".into(), new: Some(f.clone()), lease: PushLease::Unleased }];
    if let Some(id) = &record_id {
        pushes.push(PushRef { refname: evidence_ref.clone(), new: Some(id.clone()), lease: PushLease::Unleased });
    }
    assert_eq!(other.push_labelled("origin", &pushes, None, true).unwrap(), vec![PushOutcome::Pushed; pushes.len()]);
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    let answer = publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, Some(&rule), Some(&hotfix_rule()), &h).unwrap();
    if evidenced {
        assert_eq!(answer, HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: f.clone() })));
        assert_eq!(fx.branch("main"), f);
        assert_eq!(fx.git.read_ref(&evidence_ref).unwrap(), record_id);
        let records = log.read_op_log().unwrap().records;
        let op = records.iter().find(|r| r.kind == "publish-hotfix-fetched" && r.phase == OpPhase::Done).unwrap();
        assert_eq!(op.moves, vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: f.clone() }]);
    } else {
        assert_eq!(answer, HotfixJudged::Checked(CheckedPublish::OriginUnevidenced { found: f.clone(), names: vec!["publish-proof".into()] }));
        assert_eq!(fx.branch("main"), fx.base);
    }
    assert_eq!(fx.remote_main(), f);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing(), state);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit));
}

#[test]
fn evidenced_remote_is_taken_in_without_backing_out() { moved_remote(true); }
#[test]
fn unevidenced_remote_is_not_taken_in() { moved_remote(false); }
