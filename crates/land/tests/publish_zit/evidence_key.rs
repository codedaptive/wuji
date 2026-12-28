// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED, SQUASH_FILES, SQUASH_REF};
use join_memory::JoinMemory;
use land::{land_batch_checked_settling, publish_with_push_judged_recorded};
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};
use wuji_types::{BatchLandAnswer, PublishJudged, Receipts, RefUpdate};

fn publish_with_push_judged_recorded_config(config: &str, guarded: bool) {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let origin_log = LogMemory::new(&fx.remote);
    let join = JoinMemory::new(&fx.git);
    for common in [fx.git.common_dir().unwrap(), fx.remote.common_dir().unwrap()] {
        fx.fs.write_whole(&common.join("wuji/config.json"), config.as_bytes()).unwrap();
    }
    if guarded {
        fx.remote.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: fx.base.clone() }]).unwrap();
        fx.remote.put_on_branch(Path::new(if cfg!(windows) { r"C:\remote" } else { "/remote" }), "refs/heads/wuji-top", None).unwrap();
    }
    let squash = fx.squash(&fx.base, &SQUASH_FILES);
    fx.set_ref(SQUASH_REF, &squash.commit);
    let landed = land_batch_checked_settling(&fx.git, &log, &join, &fx.fs, &refs(), &squash, ACTOR, &Receipts(&|_: &Path| false)).unwrap();
    assert_eq!(landed.answer, BatchLandAnswer::Landed { integration: squash.commit.clone() });
    let origin = if guarded { Some((&fx.remote, &origin_log)) } else { NOT_GUARDED };
    let answer = publish_with_push_judged_recorded(&fx.git, &log, origin, &fx.fs, &refs(), ACTOR, true, false).unwrap();
    assert_eq!(answer, PublishJudged::Published { origin: squash.commit.clone(), pushed: true });
    assert_eq!(fx.remote_main(), Some(squash.commit));
    for git in [&fx.git, &fx.remote] {
        assert!(git.list_refs("refs/wuji/evidence/").unwrap().is_empty());
        assert!(git.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    }
}

macro_rules! cases {
    ($($name:ident: $config:expr, $guarded:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { publish_with_push_judged_recorded_config($config, $guarded); }
    )+};
}
cases!(
    unguarded_no_evidence_key: "{}", false;
    unguarded_ignored_evidence_key: r#"{"evidence":{"land":["approval"],"publish":["ccjin-proven"]}}"#, false;
    guarded_no_evidence_key: "{}", true;
    guarded_ignored_evidence_key: r#"{"evidence":{"land":["approval"],"publish":["ccjin-proven"]}}"#, true;
);
