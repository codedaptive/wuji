// codechi:test rit
use super::fixture::{pause_path, paused};
use crate::{after_publish::fixture::World, json::{self, check, Value}, support::{raw, write}};
use std::{fs, path::Path};
use wuji_api::GitRepo;
use wuji_types::Oid;

fn conflict_on_a_bridged_zone() -> (World, Oid, Oid) {
    let w = World::new();
    let joined = w.b_join("first", &[("src/file", b"zone change\n"), ("src/a-resolved", b"zone addition\n")]);
    let partner = w.s.f.commit(&w.s.f.base, &[("sub/partner", b"partner work\n")], "partner work\n");
    w.bridge(&partner, "bridge\n");
    w.core(&[("src/file", b"published change\n")]);
    let squash = json::read(w.s.command(w.s.f.git.repo(), &["squash", "core"]).output().unwrap(), "squash", 0);
    w.s.app(&["land", squash.text("commit")], 0, "landed");
    w.s.app(&["publish"], 0, "published");
    (w, joined, partner)
}

fn replace_in_state(path: &Path, key: &str, old: serde_json::Value, new: serde_json::Value) {
    let text = fs::read_to_string(path).unwrap();
    let state: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(state[key], old, "{key}");
    let updated = text.replacen(&format!("\"{key}\":{old}"), &format!("\"{key}\":{new}"), 1);
    assert_ne!(updated, text, "{key}");
    fs::write(path, updated).unwrap();
}

#[test]
fn zone_resolve_refuses_a_partner_pause_with_fresh_replay() {
    let (w, joined, partner) = conflict_on_a_bridged_zone();
    let tip = w.tip("b");
    paused(&w);
    let pause = pause_path(&w);
    check(w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap(), "resolve", 1, "files-written");
    assert!(fs::read_to_string(w.b.join("src/file")).unwrap().contains("<<<<<<<"));
    write(&w.b, "src/file", b"resolved change\n");
    replace_in_state(&pause, "commit", serde_json::json!(joined.as_str()), serde_json::json!(partner.as_str()));
    replace_in_state(&pause, "resolved", serde_json::json!([]), serde_json::json!(["src/a-resolved"]));

    let before = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let folder = w.folder_state(&w.b);
    let refused = check(w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap(), "resolve", 3, "refused");
    assert_eq!(refused.text("owner"), "the zone's coordinator");
    assert_eq!(refused.strings("lines"), &[format!(
        "{} is a partner's commit a bridge merge keeps, so its resolution is not replayed", &partner.as_str()[..12]
    )]);
    assert_eq!(refused.text("next"), format!(
        "put src/a-resolved, src/file back as {} has them (remove those it lacks), remove {} by hand, then ccwuji \
         after-publish --move b",
        &tip.as_str()[..12], pause.display()
    ));
    assert_eq!(refused.object("fresh_replay"), &[
        ("tip".to_string(), Value::Text(tip.to_string())),
        ("files".to_string(), Value::Texts(vec!["src/a-resolved".into(), "src/file".into()])),
        ("state".to_string(), Value::Text(pause.display().to_string())),
    ]);
    assert_eq!(w.tip("b"), tip);
    assert_eq!(fs::read(&pause).unwrap(), before);
    assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(w.folder_state(&w.b), folder);
}
