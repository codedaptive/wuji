// codechi:test zit
mod support;
use support::Owner;
use oplog_files::Files;
use std::fs;

#[test]
fn held_lock_refuses_acquire_through_another_spelling_of_the_store() {
    let owner = Owner::fresh();
    let common = owner.common.join("common");
    fs::create_dir(&common).unwrap();
    let mut spellings = vec![common.join("../common")];
    #[cfg(unix)]
    {
        let link = owner.common.join("link");
        std::os::unix::fs::symlink(&common, &link).unwrap();
        spellings.push(link);
    }
    let upper = owner.common.join("COMMON");
    if upper.is_dir() {
        spellings.push(upper);
    }
    let first = Files::at(&common);
    let locks = first.store().locks;
    for spelling in spellings {
        let second = Files::at(&spelling);
        let alias = second.store().locks;
        assert!(locks.publish("land.lock", "first").unwrap());
        assert!(!alias.publish("land.lock", "second").unwrap(), "{spelling:?}");
        assert_eq!(alias.read("land.lock").unwrap().as_deref(), Some("first"));
        assert!(locks.remove("land.lock").unwrap());
        assert!(alias.publish("land.lock", "second").unwrap());
        assert!(locks.remove("land.lock").unwrap());
    }
    assert!(!owner.files.store().locks.path("land.lock").exists());
}
