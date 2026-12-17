// codechi:test rit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR, SQUASH_REF};
use crate::plain_git::{commit, plain, set_identity, tree};
use gitio::Git;
use land::{publish_hotfix_recorded, CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome};
use oplog::{read_op_log, OpPhase, RefMove};

macro_rules! remote_case {
    ($name:ident, $evidence:expr) => {
        #[test]
        fn $name() { moved_remote($evidence); }
    };
}
remote_case!(evidenced_remote_is_taken_in_without_backing_out, true);
remote_case!(unevidenced_remote_is_not_taken_in, false);

fn moved_remote(evidenced: bool) {
    let fx = Fixture::new();
    let squash = fx.landed();
    let state = fx.landing();
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let clone = fx.elsewhere.path.join("other");
    plain(&fx.elsewhere.path, &["clone", "--quiet", fx.remote.repo.to_str().unwrap(), clone.to_str().unwrap()], &[]);
    set_identity(&clone);
    plain(&clone, &["config", "user.name", "Other"], &[]);
    plain(&clone, &["config", "user.email", "other@example.invalid"], &[]);
    let other = Git::new(&clone);
    let f = commit(&other, &tree(&other, &[("a.txt", "base\n"), ("other.txt", "other\n")]),
        std::slice::from_ref(&fx.base), "other\n");
    let evidence_ref = format!("refs/wuji/evidence/{f}/hotfix-proof");
    let record_id = if evidenced { Some(record(&other, "hotfix-proof", &f)) } else { None };
    if evidenced {
        plain(&clone, &["push", "--atomic", "origin", &format!("{f}:refs/heads/main"), &format!("{evidence_ref}:{evidence_ref}")], &[]);
    } else {
        plain(&clone, &["push", "origin", &format!("{f}:refs/heads/main")], &[]);
    }
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    let answer = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&rule), Some(&hotfix_rule()), &h).unwrap();
    if evidenced {
        assert_eq!(answer, HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: f.clone() })));
        assert_eq!(fx.branch("main"), f);
        assert_eq!(fx.git.read_ref(&evidence_ref).unwrap(), record_id);
        let records = read_op_log(&fx.common).unwrap().records;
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
