use crate::{json::{check, Report}, support::*};
use std::{fs, path::{Path, PathBuf}};
use std::time::Duration;
use wuji_api::{GitRepo, LogOps};

pub fn record_path(f: &Fixture, folder: &Path) -> PathBuf {
    folders::record::record_path(&f.git.git_dir(folder).unwrap())
}

pub fn before(f: &Fixture, folder: &Path) -> Vec<Option<Vec<u8>>> {
    let dir = f.git.git_dir(folder).unwrap();
    vec![
        Some(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"])),
        fs::read(dir.join("index")).ok(), fs::read(dir.join("index.lock")).ok(),
        fs::read(record_path(f, folder)).ok(), fs::read(oplog_files::oplog_path(&f.common)).ok(),
        fs::read(dir.join("wuji-join.json")).ok(), fs::read(folder.join("src/file")).ok(),
        fs::read(f.common.join("wuji/config.json")).ok(),
    ]
}

pub fn status(f: &Fixture, outcome: &str) -> Report {
    status_at(f, &f.request, outcome)
}

pub fn status_at(f: &Fixture, folder: &Path, outcome: &str) -> Report {
    let old = before(f, folder);
    let report = check(f.command(folder, &["--json", "status"]).output().unwrap(), "status", 0, outcome);
    assert_eq!(before(f, folder), old, "status must not change raw index/lock, refs, record, op log, pause or files");
    report
}

pub fn peer(f: &Fixture, name: &str, paths: &[String]) -> PathBuf {
    let folder = f.root.join(name);
    let files = oplog_files::Files::at(&f.common);
    let log = oplog::Log::new(&f.git, files.store());
    log.recover().unwrap();
    folders::make_request_folder_waiting(&setup(&f.git, &folder), &log, "core", name, paths, wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    folder
}
