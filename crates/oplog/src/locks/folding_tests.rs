// codechi:test zut
use super::folding::Folding;
use oplog_memory::Memory;
use std::collections::BTreeMap;
use std::path::Path;
use wuji_api::LockFiles;

#[test]
fn folding_answers_any_spelling_of_a_stored_name() {
    let m = Memory::new(Path::new("common"));
    m.set_lock_text("land.lock", "x");
    let disk = Folding(&m);
    for (name, expected) in [("LAND.lock", Some("x")), ("Folders.lock", None)] {
        assert_eq!(disk.read(name).unwrap().as_deref(), expected, "read {name}");
    }
    assert_eq!(disk.path("LAND.lock"), Path::new("common/wuji/locks/land.lock"));
    assert!(disk.remove("LAND.lock").unwrap());
    assert!(m.lock_files().is_empty());

    for (name, published, expected) in [
        ("LAND.lock", false, BTreeMap::from([("land.lock".into(), "x".into())])),
        ("Folders.lock", true, BTreeMap::from([
            ("land.lock".into(), "x".into()), ("Folders.lock".into(), "y".into()),
        ])),
    ] {
        let m = Memory::new(Path::new("common"));
        m.set_lock_text("land.lock", "x");
        assert_eq!(Folding(&m).publish(name, "y").unwrap(), published, "publish {name}");
        assert_eq!(m.lock_files(), expected, "publish {name}");
    }
}
