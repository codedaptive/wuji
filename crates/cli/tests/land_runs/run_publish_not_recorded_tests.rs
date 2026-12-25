// codechi:test rit
use std::fs;

use gitio::Git;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;
use crate::{json, during_push::during_push, support::{raw, Fixture, ZONE}};

const MAIN: &str = "refs/heads/main";
const INTEGRATION: &str = "refs/heads/integration";

fn push_not_recorded(hotfix: bool, refuse: bool) {
    let f = Fixture::new();
    let path = f.tmp.0.join("origin.git");
    raw(&f.git, &["init", "-q", "--bare", "--initial-branch=main", path.to_str().unwrap()]);
    raw(&f.git, &["remote", "add", "origin", path.to_str().unwrap()]);
    raw(&f.git, &["push", "-q", "origin", "refs/heads/main:refs/heads/main"]);
    let bare = Git::new(path);
    raw(&f.git, &["checkout", "-q", "--detach"]);
    raw(&f.git, &["update-ref", INTEGRATION, f.base.as_str()]);
    let tip = if hotfix {
        let config = f.common.join("wuji/config.json");
        let mut text = fs::read_to_string(&config).unwrap();
        let start = text.find("\"evidence\":{").unwrap();
        let end = start + text[start..].find('}').unwrap() + 1;
        text.replace_range(start..end, "\"evidence\":{\"land\":[],\"publish\":[],\"hotfix\":[]}");
        fs::write(config, text).unwrap();
        f.commit(&f.base, &[("src/hotfix", b"fix\n")], "hotfix\n")
    } else {
        let zone = f.commit(&f.base, &[("src/file", b"zone\n")], "zone\n");
        raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
        let report = json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "squash", "core"]).output().unwrap(), "squash", 0, "squashed");
        let tip = Oid::parse(report.text("commit")).unwrap();
        json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "land", tip.as_str()]).output().unwrap(), "land", 0, "landed");
        tip
    };
    let verb = if hotfix { "publish-hotfix" } else { "publish" };
    let mut args = vec!["--json", "--actor", "test", verb];
    if hotfix { args.push(tip.as_str()); }
    let output = during_push(f.git.repo(), &f.common, refuse, || f.command(f.git.repo(), &args).output().unwrap());
    let report = json::read(output, verb, 5);
    let state = if refuse { "refused" } else { "pushed" };
    assert!(report.lines().contains(&format!("the push ran ({state}) but the op log did not record it")));
    let next = if hotfix { format!("ccwuji publish-hotfix {tip} --actor <name>") } else { "ccwuji publish --actor <name>".to_string() };
    assert_eq!(report.text("next"), next);
    assert_eq!(f.git.read_ref(MAIN).unwrap(), Some(f.base.clone()));
    assert_eq!(bare.read_ref(MAIN).unwrap(), Some(if refuse { f.base.clone() } else { tip }));
    let records = crate::support::with_store(&f.common, |store| oplog::read_op_log_in(store)).unwrap().records;
    let open: Vec<_> = wuji_types::open_intents(&records).into_iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(open.len(), 1);
}

macro_rules! rows {
    ($($name:ident: ($hotfix:expr, $refuse:expr)),* $(,)?) => { $(
        #[test] fn $name() { push_not_recorded($hotfix, $refuse); }
    )* };
}
rows! {
    publish_push_landed: (false, false),
    publish_push_refused: (false, true),
    hotfix_push_landed: (true, false),
    hotfix_push_refused: (true, true),
}
