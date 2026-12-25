// codechi:test zit
mod support;
#[path = "support/race.rs"]
mod race;
use support::Owner;
use std::io::{Read, Write};
use std::fs;
use oplog_files::Files;

#[test]
fn path() {
    let owner = Owner::fresh();
    assert_eq!(owner.files.store().locks.path("land.lock"), owner.common.join("wuji/locks/land.lock"));
}

#[test]
fn list() {
    let owner = Owner::fresh();
    let locks = owner.files.store().locks;
    let folder = owner.common.join("wuji/locks");
    assert!(!folder.exists());
    assert_eq!(locks.list().unwrap(), Vec::<String>::new());
    assert!(!folder.exists());
    assert!(locks.publish("land.lock.takeover", "guard").unwrap());
    fs::write(locks.path("land.lock.123.456.0.tmp"), b"partial").unwrap();
    assert_eq!(locks.list().unwrap(), ["land.lock.takeover"]);
}

#[test]
fn publish() {
    let owner = Owner::fresh();
    let outputs = race::race(&owner.common, "publisher");
    let winners: Vec<_> = outputs.iter().enumerate().filter(|(_, text)| text.contains("WINNER")).collect();
    assert_eq!(winners.len(), 1);
    let expected = ["first", "second"][winners[0].0];
    let locks = owner.files.store().locks;
    assert_eq!(locks.read("land.lock").unwrap().unwrap(), expected.repeat(8192));
    assert_eq!(fs::read_dir(owner.common.join("wuji/locks")).unwrap().count(), 1);
}

#[test]
#[ignore = "subprocess entry point"]
fn publisher() {
    let common = std::path::PathBuf::from(std::env::var_os("WUJI_FILES_RACE").unwrap());
    let files = Files::at(&common);
    let locks = files.store().locks;
    let text = std::env::var("WUJI_FILES_ACTOR").unwrap().repeat(8192);
    std::io::stderr().write_all(b"R").unwrap();
    std::io::stdin().read_exact(&mut [0]).unwrap();
    if locks.publish("land.lock", &text).unwrap() {
        println!("WINNER");
    }
    let found = locks.read("land.lock").unwrap().unwrap();
    assert!(found == "first".repeat(8192) || found == "second".repeat(8192));
}
