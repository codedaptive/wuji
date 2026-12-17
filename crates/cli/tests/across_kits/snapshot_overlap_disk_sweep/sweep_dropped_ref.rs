// codechi:test zit
use super::fixture::{app, ref_at, saved, World};
use crate::{json::{self, Value}, support::write};

#[test]
fn sweep_dropped_ref_only_when_explicitly_named() {
    let w = World::new();
    let request = w.request("core", "discard");
    write(&request, "src/file", b"unjoined work\n");
    saved(&w, &request, "Save unjoined work");
    let tip = ref_at(&w, "refs/heads/req/core/discard").unwrap();
    assert_ne!(Some(tip.clone()), ref_at(&w, "refs/heads/zone/core"));
    let dropped = app(&w, &["folder", "remove", request.to_str().unwrap(), "--drop"], 0, "dropped");
    let fields = dropped.object("dropped");
    let Value::Text(branch) = &fields.iter().find(|(key, _)| key == "branch").unwrap().1 else {
        panic!("drop must keep its unjoined branch")
    };
    assert!(branch.starts_with("refs/wuji/dropped/core/discard/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(ref_at(&w, branch), Some(tip.clone()));
    let out = w.s.f.command(&w.s.f.git.repo, &["--json", "--actor", "snapshot-overlap-disk-sweep", "sweep"]).output().unwrap();
    let plain = json::read(out, "sweep", 0);
    assert!(!plain.strings("deleted").contains(branch));
    assert_eq!(ref_at(&w, branch), Some(tip));
    let explicit = app(&w, &["sweep", "--ref", branch], 0, "swept");
    assert!(explicit.strings("deleted").contains(branch));
    assert_eq!(ref_at(&w, branch), None);
}
