// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR, NOT_GUARDED};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};
use wuji_types::{HotfixJudged, RefUpdate};

fn publish_hotfix_recorded_config(config: &str, guarded: bool) {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let origin_log = LogMemory::new(&fx.remote);
    for common in [fx.git.common_dir().unwrap(), fx.remote.common_dir().unwrap()] {
        fx.fs.write_whole(&common.join("wuji/config.json"), config.as_bytes()).unwrap();
    }
    if guarded {
        fx.remote.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: fx.base.clone() }]).unwrap();
        fx.remote.put_on_branch(Path::new(if cfg!(windows) { r"C:\remote" } else { "/remote" }), "refs/heads/wuji-top", None).unwrap();
    }
    let hotfix = fx.hotfix();
    let origin = if guarded { Some((&fx.remote, &origin_log)) } else { NOT_GUARDED };
    let answer = publish_hotfix_recorded(&fx.git, &log, origin, &fx.fs, &refs(), ACTOR, true, false, &hotfix).unwrap();
    assert_eq!(answer, HotfixJudged::Published { origin: hotfix.clone(), integration_followed: true, pushed: true });
    assert_eq!(fx.remote_main(), hotfix);
    for git in [&fx.git, &fx.remote] {
        assert!(git.list_refs("refs/wuji/evidence/").unwrap().is_empty());
        assert!(git.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    }
}

macro_rules! cases {
    ($($name:ident: $config:expr, $guarded:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { publish_hotfix_recorded_config($config, $guarded); }
    )+};
}
cases!(
    unguarded_no_evidence_key: "{}", false;
    unguarded_ignored_evidence_key: r#"{"evidence":{"land":["approval"],"publish":["ccjin-proven"]}}"#, false;
    guarded_no_evidence_key: "{}", true;
    guarded_ignored_evidence_key: r#"{"evidence":{"land":["approval"],"publish":["ccjin-proven"]}}"#, true;
);
