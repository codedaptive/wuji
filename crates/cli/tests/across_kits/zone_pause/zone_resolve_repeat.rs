// codechi:test zit
use super::fixture::{pause_path, paused};
use crate::{after_publish::fixture::World, json::{self, check}, support::{raw, write}};
use std::fs;
use wuji_api::{GitHistory, GitRefs, GitRepo};

fn assert_no_markers(w: &World, refs: &[&str]) {
    for reference in refs {
        let commits = raw(&w.s.f.git, &["rev-list", reference]);
        for commit in std::str::from_utf8(&commits).unwrap().lines() {
            let tree = raw(&w.s.f.git, &["ls-tree", "-r", commit]);
            for entry in std::str::from_utf8(&tree).unwrap().lines() {
                let mut words = entry.split_whitespace();
                let _mode = words.next().unwrap();
                let kind = words.next().unwrap();
                let object = words.next().unwrap();
                if kind != "blob" { continue; }
                let blob = raw(&w.s.f.git, &["cat-file", "-p", object]);
                for line in blob.split(|byte| *byte == b'\n') {
                    assert!(!line.starts_with(b"<<<<<<< ") && !line.starts_with(b">>>>>>> "),
                        "marker in {reference} at {commit}: {entry}");
                }
            }
        }
    }
}

#[test]
fn zone_resolve_repeat_with_markers_leaves_the_pause_unchanged() {
    let w = World::new();
    let zone = format!("Zone paragraph: {}\n", "zone words ".repeat(30));
    let core = format!("Core paragraph: {}\n", "core words ".repeat(30));
    let resolved = format!("Resolved paragraph: {}\n", "resolved words ".repeat(30));
    let old = w.b_join("first", &[("src/file", zone.as_bytes())]);
    w.core(&[("src/file", core.as_bytes())]);
    let squash = json::read(w.s.command(w.s.f.git.repo(), &["squash", "core"]).output().unwrap(), "squash", 0);
    w.s.app(&["land", squash.text("commit")], 0, "landed");
    w.s.app(&["publish"], 0, "published");
    let origin = w.s.f.git.read_ref("refs/heads/main").unwrap().unwrap();
    assert_eq!(old.as_str().len(), 40);
    assert_eq!(origin.as_str().len(), 40);
    paused(&w);
    let pause = pause_path(&w);
    assert!(pause.exists());
    let resolve = || w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap();
    json::read(resolve(), "resolve", 1);
    let file = w.b.join("src/file");
    let written = fs::read(&file).unwrap();
    assert!(written.split(|byte| *byte == b'\n').any(|line| line.starts_with(b"<<<<<<< ")));
    assert!(written.split(|byte| *byte == b'\n').any(|line| line.starts_with(b">>>>>>> ")));
    let marked = format!("<<<<<<< {old}\n{zone}=======\n{core}>>>>>>> {origin}\n");
    write(&w.b, "src/file", marked.as_bytes());
    let before_file = fs::read(&file).unwrap();
    let before_pause = fs::read(&pause).unwrap();
    assert_eq!(w.tip("b"), old);
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    for _ in 0..2 {
        let answer = check(resolve(), "resolve", 1, "still-marked");
        assert_eq!(answer.text("next"), "fix the files, then ccwuji resolve --actor <name>");
        assert!(answer.strings("lines").iter().any(|line| line == "  src/file (lines 1, 3, 5)"));
        assert_eq!(fs::read(&pause).unwrap(), before_pause);
        assert_eq!(fs::read(&file).unwrap(), before_file);
        assert_eq!(w.tip("b"), old);
        assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
        let names = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/zone/b", "refs/wuji"]);
        let names = std::str::from_utf8(&names).unwrap();
        let selected: Vec<&str> = names.lines().collect();
        assert!(selected.contains(&"refs/heads/zone/b"));
        assert_no_markers(&w, &selected);
    }
    write(&w.b, "src/file", resolved.as_bytes());
    let done = json::read(resolve(), "resolve", 0);
    assert_eq!(done.text("next"), "ccwuji status");
    let tip = w.tip("b");
    assert_ne!(tip, old);
    assert_eq!(w.s.f.git.merge_base(&origin, &tip).unwrap(), Some(origin));
    assert!(!pause.exists());
    let committed = raw(&w.s.f.git, &["show", &format!("{tip}:src/file")]);
    assert_eq!(committed, fs::read(&file).unwrap());
    assert_eq!(committed, resolved.as_bytes());
    assert_no_markers(&w, &["refs/heads/zone/b"]);
}
