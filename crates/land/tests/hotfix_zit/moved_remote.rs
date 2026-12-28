// codechi:test zit
use crate::fixture::{commit, refs, Fixture, ACTOR, NOT_GUARDED, SQUASH_REF};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use wuji_api::{GitRefs, GitRemote, LogOps};
use wuji_types::{
    HotfixJudged, OpPhase, PushLease, PushOutcome, PushRef, RefMove,
};

#[test]
fn remote_is_taken_in_without_backing_out() {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let squash = fx.landed();
    let state = fx.landing();
    let h = fx.hotfix();
    let other = git_memory::GitMemory::new(if cfg!(windows) { r"C:\other" } else { "/other" });
    other.add_remote("origin", &fx.remote);
    other.fetch_ref("origin", "refs/heads/main", "refs/heads/main").unwrap();
    let f = commit(&other, &[("a.txt", "base\n"), ("other.txt", "other\n")], std::slice::from_ref(&fx.base), "other\n");
    let pushes = [PushRef { refname: "refs/heads/main".into(), new: Some(f.clone()), lease: PushLease::Unleased }];
    assert_eq!(other.push_labelled("origin", &pushes, None, true).unwrap(), vec![PushOutcome::Pushed; pushes.len()]);
    let answer = publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, true, false, &h).unwrap();
    assert_eq!(answer, HotfixJudged::OriginMoved { found: f.clone() });
    assert_eq!(fx.branch("main"), f);
    let records = log.read_op_log().unwrap().records;
    let op = records.iter().find(|r| r.kind == "publish-hotfix-fetched" && r.phase == OpPhase::Done).unwrap();
    assert_eq!(op.moves, vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: f.clone() }]);
    assert_eq!(fx.remote_main(), f);
    assert_eq!(fx.branch("integration"), squash.commit);
    assert_eq!(fx.landing(), state);
    assert_eq!(fx.git.read_ref(SQUASH_REF).unwrap(), Some(squash.commit));
}
