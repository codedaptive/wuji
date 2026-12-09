use super::fixture::{ours, World};
use crate::support::{raw, ZONE};
use gitio::Oid;
use std::fs;

fn blob(w: &World, commit: &Oid) -> String {
    String::from_utf8(raw(&w.s.f.git, &["rev-parse", &format!("{commit}:src/file")]))
        .unwrap().trim().to_string()
}

fn undo_store_case(changed: bool) {
    let w = World::new();
    let old = w.s.f.save_topic();
    let zone = w.s.f.commit(&w.s.f.base, &[("src/file", b"zone conflict\n")], "zone conflict\n");
    let literal = w.s.f.commit(&old, &[("src/file", b"chosen resolution\n")], "literal resolution\n");
    let key = format!("{}-{}-{}", blob(&w, &w.s.f.base), blob(&w, &zone), blob(&w, &old));
    let chosen = blob(&w, &literal);
    let other = blob(&w, &old);
    let entry = w.s.f.common.join("wuji/resolutions").join(&key);
    raw(&w.s.f.git, &["update-ref", ZONE, zone.as_str()]);
    ours(&w, &["join"], 1, "conflicted");
    ours(&w, &["resolve"], 1, "files-written");
    w.s.f.write("src/file", b"chosen resolution\n");
    w.s.f.write("sub/keep", b"owner's unrelated edit\n");
    ours(&w, &["resolve"], 0, "rebased");
    assert_eq!(fs::read_to_string(&entry).unwrap(), format!("{chosen}\n"));
    if changed { fs::write(&entry, format!("{other}\n")).unwrap(); }
    let kept = format!("remembered resolution {key} was changed since, so it is kept");
    let report = ours(&w, &["undo"], 0, "undone");
    let lines: Vec<_> = report.strings("lines").iter().filter(|line| line.contains("remembered resolution")).collect();
    assert_eq!(lines, if changed { vec![&kept] } else { vec![] });
    let expected = changed.then(|| format!("{other}\n"));
    assert_eq!(fs::read_to_string(&entry).ok(), expected);
    let repeat = ours(&w, &["undo"], 0, "already-done");
    let lines: Vec<_> = repeat.strings("lines").iter().filter(|line| line.contains("remembered resolution")).collect();
    assert_eq!(lines, if changed { vec![&kept] } else { vec![] });
    assert_eq!(fs::read_to_string(&entry).ok(), expected);
}

macro_rules! undo_store_rows {
    ($($name:ident: $changed:expr),+ $(,)?) => {$(
        #[test]
        fn $name() { undo_store_case($changed); }
    )+};
}
undo_store_rows! {
    undo_store_absent_before_resolve: false,
    undo_store_changed_since_resolve: true,
}
