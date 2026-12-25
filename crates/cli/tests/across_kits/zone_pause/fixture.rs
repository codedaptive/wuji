use crate::{after_publish::fixture::World, json::{self, Report, Value}, support::write};
use std::path::PathBuf;
use wuji_api::{GitRefs, GitRepo};
use wuji_types::Oid;

pub fn conflict() -> (World, Oid, Oid) {
    conflict_with_core(&[("src/file", b"published change\n")])
}

pub fn conflict_with_core(edits: &[(&str, &[u8])]) -> (World, Oid, Oid) {
    let w = World::new();
    let tip = w.b_join("first", &[("src/file", b"zone change\n")]);
    w.core(edits);
    let squash = json::read(w.s.command(w.s.f.git.repo(), &["squash", "core"]).output().unwrap(), "squash", 0);
    w.s.app(&["land", squash.text("commit")], 0, "landed");
    w.s.app(&["publish"], 0, "published");
    let origin = w.s.f.git.read_ref("refs/heads/main").unwrap().unwrap();
    (w, tip, origin)
}

pub fn pause_path(w: &World) -> PathBuf {
    w.s.f.git.git_dir(&w.b).unwrap().join("wuji-zone-replay.json")
}

pub fn paused(w: &World) -> Report { w.after(0, "after-published") }

pub fn field(object: &[(String, Value)], name: &str, expected: Value) {
    assert!(object.contains(&(name.to_string(), expected)), "missing {name} in {object:?}");
}

pub fn request_work(w: &World) -> PathBuf {
    let request = w.request("b", "later");
    write(&request, "src/later", b"later work\n");
    request
}
