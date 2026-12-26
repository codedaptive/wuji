// codechi:test zit
use super::fixture::{pause_path, paused};
use crate::{after_publish::fixture::World, json::{self, check}, support::{raw, write, Config, ZoneConfig}};
use std::{fs, process::Output};
use wuji_api::{GitHistory, GitRefs, GitRepo};
use wuji_types::Oid;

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

fn config(w: &World) -> Config {
    let mut config = w.s.f.init_args.clone();
    config.zones.insert("b".into(), ZoneConfig { paths: vec!["src".into(), "sub".into()] });
    config
}

fn repeat_marked(w: &World, path: &str, tip: &Oid, resolve: &dyn Fn() -> Output) {
    let (file, pause) = (w.b.join(path), pause_path(w));
    let before_file = fs::read(&file).unwrap();
    let before_pause = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    for _ in 0..2 {
        let answer = check(resolve(), "resolve", 1, "still-marked");
        assert!(answer.text("next").contains("ccwuji resolve --actor <name>"));
        assert!(answer.strings("lines").iter().any(|line| line == &format!("  {path} (lines 1, 3, 5)")));
        assert_eq!(fs::read(&pause).unwrap(), before_pause);
        assert_eq!(fs::read(&file).unwrap(), before_file);
        assert_eq!(&w.tip("b"), tip);
        assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
        let names = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname)", "refs/heads/zone/b", "refs/wuji"]);
        let names = std::str::from_utf8(&names).unwrap();
        let selected: Vec<&str> = names.lines().collect();
        assert!(selected.contains(&"refs/heads/zone/b"));
        assert_no_markers(w, &selected);
    }
}

fn repeat_then_clean(w: &World, path: &str, settings: Option<&Config>) {
    let zone = format!("Zone paragraph: {}\n", "zone words ".repeat(30));
    let core = format!("Core paragraph: {}\n", "core words ".repeat(30));
    let resolved = format!("Resolved paragraph: {}\n", "resolved words ".repeat(30));
    let old = w.b_join("first", &[(path, zone.as_bytes())]);
    w.core(&[(path, core.as_bytes())]);
    let squash = json::read(w.s.command(w.s.f.git.repo(), &["squash", "core"]).output().unwrap(), "squash", 0);
    w.s.app(&["land", squash.text("commit")], 0, "landed");
    w.s.app(&["publish"], 0, "published");
    let origin = w.s.f.git.read_ref("refs/heads/main").unwrap().unwrap();
    assert_eq!(old.as_str().len(), 40);
    assert_eq!(origin.as_str().len(), 40);
    paused(w);
    let pause = pause_path(w);
    assert!(pause.exists());
    if let Some(settings) = settings { w.s.f.configure(settings); }
    let resolve = || w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap();
    json::read(resolve(), "resolve", 1);
    let file = w.b.join(path);
    let written = fs::read(&file).unwrap();
    assert!(written.split(|byte| *byte == b'\n').any(|line| line.starts_with(b"<<<<<<< ")));
    assert!(written.split(|byte| *byte == b'\n').any(|line| line.starts_with(b">>>>>>> ")));
    let marked = format!("<<<<<<< {old}\n{zone}=======\n{core}>>>>>>> {origin}\n");
    write(&w.b, path, marked.as_bytes());
    assert_eq!(w.tip("b"), old);
    repeat_marked(w, path, &old, &resolve);
    write(&w.b, path, resolved.as_bytes());
    let done = json::read(resolve(), "resolve", 0);
    assert_eq!(done.text("next"), "ccwuji status");
    assert!(!done.strings("lines").iter().any(|line| line.contains(path)));
    let tip = w.tip("b");
    assert_ne!(tip, old);
    assert_eq!(w.s.f.git.merge_base(&origin, &tip).unwrap(), Some(origin));
    assert!(!pause.exists());
    let committed = raw(&w.s.f.git, &["show", &format!("{tip}:{path}")]);
    assert_eq!(committed, fs::read(&file).unwrap());
    assert_eq!(committed, resolved.as_bytes());
    assert_no_markers(w, &["refs/heads/zone/b"]);
}

#[test]
fn zone_resolve_repeat_with_markers_leaves_the_pause_unchanged() {
    repeat_then_clean(&World::new(), "src/file", None);
}

#[test]
fn zone_resolve_repeat_with_markers_over_the_cap() {
    const ADDED: &str = "src/added";
    let w = World::new();
    let git = &w.s.f.git;
    let zone = format!("Zone paragraph: {}\n", "zone words ".repeat(30));
    let core = format!("Core paragraph: {}\n", "core words ".repeat(30));
    let first = w.b_join("first", &[(ADDED, zone.as_bytes())]);
    let second = w.request("b", "second");
    fs::remove_file(second.join(ADDED)).unwrap();
    let dropped = w.join(&second, "b", "second", &[]);
    assert!(raw(git, &["ls-tree", dropped.as_str(), "--", ADDED]).is_empty());
    w.core(&[(ADDED, core.as_bytes())]);
    let squash = json::read(w.s.command(git.repo(), &["squash", "core"]).output().unwrap(), "squash", 0);
    w.s.app(&["land", squash.text("commit")], 0, "landed");
    w.s.app(&["publish"], 0, "published");
    let origin = git.read_ref("refs/heads/main").unwrap().unwrap();
    paused(&w);
    let pause = pause_path(&w);
    assert!(pause.exists());
    let mut settings = config(&w);
    settings.cap_bytes = 64;
    w.s.f.configure(&settings);
    let resolve = || w.s.f.command(&w.b, &["--json", "--actor", "x", "resolve"]).output().unwrap();
    json::read(resolve(), "resolve", 1);
    let marked = format!("<<<<<<< {first}\n{zone}=======\n{core}>>>>>>> {origin}\n");
    write(&w.b, ADDED, marked.as_bytes());
    assert_eq!(w.tip("b"), dropped);
    assert_eq!(raw(&w.git(&w.b), &["rev-parse", "HEAD"]), format!("{dropped}\n").into_bytes());
    assert!(fs::metadata(w.b.join(ADDED)).unwrap().len() > 64);
    repeat_marked(&w, ADDED, &dropped, &resolve);
    write(&w.b, ADDED, zone.as_bytes());
    let done = json::read(resolve(), "resolve", 0);
    assert_eq!(done.text("next"), "ccwuji status");
    assert!(!done.strings("lines").iter().any(|line| line.contains(ADDED)));
    let tip = w.tip("b");
    assert_eq!(git.merge_base(&origin, &tip).unwrap(), Some(origin.clone()));
    assert!(!pause.exists());
    let replayed = raw(git, &["rev-list", "--reverse", &format!("{origin}..{tip}")]);
    let replayed = std::str::from_utf8(&replayed).unwrap().lines().next().unwrap().to_string();
    assert!(!raw(git, &["ls-tree", replayed.as_str(), "--", ADDED]).is_empty(), "the replay of first lacks {ADDED}");
    assert_eq!(raw(git, &["show", &format!("{replayed}:{ADDED}")]), zone.as_bytes());
    assert_no_markers(&w, &["refs/heads/zone/b"]);
}

#[test]
fn zone_resolve_repeat_with_markers_in_an_excluded_build_dir() {
    let w = World::new();
    let mut settings = config(&w);
    settings.build_dirs.push("build/".into());
    repeat_then_clean(&w, "src/build/out.txt", Some(&settings));
}
