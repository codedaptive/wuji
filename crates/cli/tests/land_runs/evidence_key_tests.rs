// codechi:test zit
#[path = "land_flow/fixture.rs"]
mod fixture;

use fixture::Landing;
use serde_json::{json, Value};
use std::fs;

fn evidence_key(s: &Landing, present: bool) {
    let path = s.f.common.join("wuji/config.json");
    let mut config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let fields = config.as_object_mut().unwrap();
    if present {
        fields.insert("evidence".into(), json!({"land":["tests"],"publish":["approval"],"hotfix":["security"]}));
    } else {
        fields.remove("evidence");
    }
    fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
}

fn land_evidence_key(present: bool) {
    let s = Landing::new(false);
    evidence_key(&s, present);
    s.run("land", Some(s.squash.commit.as_str()), 0, "landed");
}

fn publish_evidence_key(present: bool) {
    let s = Landing::new(false);
    s.kit_land();
    evidence_key(&s, present);
    s.run("publish", None, 0, "published");
}

fn publish_hotfix_evidence_key(present: bool) {
    let s = Landing::new(false);
    let tip = s.f.commit(&s.f.base, &[("src/hotfix", b"hotfix work\n")], "hotfix\n");
    evidence_key(&s, present);
    s.run("publish-hotfix", Some(tip.as_str()), 0, "published");
}

macro_rules! evidence_rows {
    ($($name:ident: $test:ident($present:expr)),* $(,)?) => { $(
        #[test] fn $name() { $test($present); }
    )* };
}
evidence_rows! {
    land_without_evidence_key: land_evidence_key(false),
    land_with_evidence_key: land_evidence_key(true),
    publish_without_evidence_key: publish_evidence_key(false),
    publish_with_evidence_key: publish_evidence_key(true),
    publish_hotfix_without_evidence_key: publish_hotfix_evidence_key(false),
    publish_hotfix_with_evidence_key: publish_hotfix_evidence_key(true),
}
