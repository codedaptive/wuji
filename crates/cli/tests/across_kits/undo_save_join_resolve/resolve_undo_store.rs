// codechi:test rit
use super::fixture::{done, observe, ours, World};
use crate::support::{raw, with_store, ZONE};
use wuji_api::GitRepo;
use wuji_types::Oid;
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

#[test]
fn a_repeat_undo_over_unreadable_undo_values_refuses_and_puts_back_neither_paused_join_nor_store() {
    let w = World::new();
    let old = w.s.f.save_topic();
    let zone = w.s.f.commit(&w.s.f.base, &[("src/file", b"zone conflict\n")], "zone conflict\n");
    let literal = w.s.f.commit(&old, &[("src/file", b"chosen resolution\n")], "literal resolution\n");
    let key = format!("{}-{}-{}", blob(&w, &w.s.f.base), blob(&w, &zone), blob(&w, &old));
    let chosen = format!("{}\n", blob(&w, &literal));
    let entry = w.s.f.common.join("wuji/resolutions").join(key);
    raw(&w.s.f.git, &["update-ref", ZONE, zone.as_str()]);
    ours(&w, &["join"], 1, "conflicted");
    ours(&w, &["resolve"], 1, "files-written");
    w.s.f.write("src/file", b"chosen resolution\n");
    w.s.f.write("sub/keep", b"owner's unrelated edit\n");
    ours(&w, &["resolve"], 0, "rebased");
    assert_eq!(fs::read_to_string(&entry).unwrap(), chosen);
    let targets = done(&w, "join-rebase");
    assert_eq!(targets.len(), 1);
    let target = &targets[0].op_id;
    ours(&w, &["undo"], 0, "undone");
    let undos = done(&w, "undo");
    assert_eq!(undos.len(), 1);
    let undo = &undos[0].op_id;
    let git_dir = w.s.f.local().git_dir(&w.s.f.request).unwrap();
    let state = git_dir.join("wuji-join.json");
    fs::remove_file(&state).unwrap();
    fs::write(&entry, &chosen).unwrap();

    let mut log = with_store(&w.s.f.common, |store| oplog::read_marked_log_in(store)).unwrap();
    let mut changed = 0;
    for line in &mut log.records {
        if line.record.op_id == *target {
            for (name, value) in &mut line.values {
                if name.starts_with("resolution ") { *value = "not a paused join".into(); changed += 1; }
            }
        }
    }
    assert_eq!(changed, 2);
    let text: String = log.records.iter().map(|m|
        format!("{}\n", wuji_types::encode_marked_record(&m.record, &m.values, m.remote.as_deref()))).collect();
    fs::write(oplog_files::oplog_path(&w.s.f.common), text).unwrap();
    let before = observe(&w);
    let index = fs::read(git_dir.join("index")).unwrap();
    let report = ours(&w, &["undo"], 3, "refused");
    let lines = report.strings("lines");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], format!("op {target} was undone by op {undo}; the paused join was not put back"));
    assert!(lines[1].starts_with(&format!("the values op {target} recorded cannot be read back: ")));
    assert_eq!(report.text("next"), format!("leave the files as they are; ask the zone's coordinator if op {target} must still be undone"));
    assert!(!state.exists());
    assert_eq!(fs::read_to_string(&entry).unwrap(), chosen);
    assert_eq!(observe(&w), before);
    assert_eq!(fs::read(git_dir.join("index")).unwrap(), index);
    assert_eq!(done(&w, "undo").len(), 1);
}
