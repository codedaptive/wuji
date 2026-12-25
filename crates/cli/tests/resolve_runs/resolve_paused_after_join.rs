// codechi:test zit
use crate::support::{raw, Fixture, REQUEST, ZONE};
use std::fs;
use wuji_api::{GitFolder, GitObjects};

#[test]
fn resolve_finishes_a_conflict_after_an_earlier_join_rebase_moved_the_folder() {
    let f = Fixture::new();
    let old = f.save_topic();
    let upstream = f.advance_zone(false);
    f.report(&["--json", "join"], "join", 0, "rebased");
    let rebased = f.head();
    assert_ne!(rebased, old);
    let op = f.last_move();
    assert_eq!(op.record.kind, "join-rebase");
    let movement = op.record.moves.iter().find(|m| m.refname == REQUEST).unwrap();
    assert_eq!(movement.old.as_ref(), Some(&old));
    assert_eq!(movement.new, rebased);
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&rebased).unwrap().tree);
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());

    let zone = f.commit(&upstream, &[("src/file", b"zone work\n")], "zone conflicts\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    let paused = f.report(&["--json", "join"], "join", 1, "conflicted");
    assert_eq!(paused.strings("files"), &["src/file"]);
    assert_eq!(f.head(), rebased);
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());

    let written = f.report(&["--json", "resolve"], "resolve", 1, "files-written");
    assert_eq!(written.strings("files"), &["src/file"]);
    let markers = fs::read(f.request.join("src/file")).unwrap();
    assert!(String::from_utf8_lossy(&markers).contains("<<<<<<<"));
    assert_eq!(raw(&f.local(), &["show", ":src/file"]), markers);
    assert_ne!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&rebased).unwrap().tree);
    assert_eq!(f.head(), rebased);

    f.write("src/file", b"hand merged\n");
    let report = f.report(&["--json", "resolve"], "resolve", 0, "rebased");
    let new = f.head();
    assert_ne!(new, rebased);
    assert_eq!(report.text("from"), rebased.as_str());
    assert_eq!(report.text("to"), new.as_str());
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![zone]);
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&new).unwrap().tree);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"hand merged\n");
    assert!(f.status().is_null("paused_commit"));
}
