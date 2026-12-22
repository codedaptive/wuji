// codechi:test zit
mod support;
#[path = "support/race.rs"]
mod race;
use support::Owner;
use std::fs;
use std::io::{Read, Write};

#[test]
fn two_processes_race_the_legacy_move() {
    let owner = Owner::fresh();
    let old = owner.common.join("mortar");
    fs::create_dir(&old).unwrap();
    fs::write(old.join("oplog.jsonl"), b"legacy").unwrap();
    fs::write(owner.common.join("mortar-join.json"), b"saved").unwrap();
    let results = race::race(&owner.common, "rename_race_worker");
    assert!(results.iter().any(|s| s.contains("FOLDER_MOVED=true")));
    assert!(!old.exists());
    assert_eq!(owner.files.store().log.read().unwrap().unwrap(), b"legacy");
    assert!(!owner.common.join("mortar-join.json").exists());
    assert_eq!(fs::read(owner.common.join("wuji-join.json")).unwrap(), b"saved");
}

#[test]
#[ignore = "subprocess entry point"]
fn rename_race_worker() {
    let common = std::path::PathBuf::from(std::env::var_os("WUJI_FILES_RACE").unwrap());
    std::io::stderr().write_all(b"R").unwrap();
    std::io::stdin().read_exact(&mut [0]).unwrap();
    let moved = oplog_files::move_store_folder(&common).unwrap();
    println!("FOLDER_MOVED={}", moved.folder);
}
