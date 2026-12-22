// codechi:test zit
mod support;
use support::Owner;
use std::fs;
use wuji_types::OplogError;

#[test]
fn path() {
    let owner = Owner::fresh();
    let expected = owner.common.join("wuji/oplog.jsonl");
    assert_eq!(oplog_files::oplog_path(&owner.common), expected);
    assert_eq!(owner.files.store().log.path(), expected);
}

#[test]
fn read() {
    let owner = Owner::fresh();
    let log = owner.files.store().log;
    fs::create_dir_all(log.path()).unwrap();
    assert!(matches!(log.read(), Err(OplogError::Io { path, .. }) if path == log.path()));
}

#[test]
fn read_back() {
    let owner = Owner::fresh();
    let log = owner.files.store().log;
    fs::create_dir_all(log.path()).unwrap();
    let answer = log.read_back(&mut |_| panic!("visited a directory"));
    assert!(matches!(answer, Err(OplogError::Io { path, .. }) if path == log.path()));
}

#[test]
fn append() {
    let owner = Owner::fresh();
    let log = owner.files.store().log;
    fs::create_dir_all(log.path()).unwrap();
    assert!(matches!(log.append(b"record"), Err(OplogError::Io { path, .. }) if path == log.path()));
    fs::remove_dir(log.path()).unwrap();
    log.append(b"first").unwrap();
    assert_eq!(fs::read(log.path()).unwrap(), b"first\n");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let folder = log.path().parent().unwrap();
        let permissions = fs::metadata(folder).unwrap().permissions();
        fs::set_permissions(folder, fs::Permissions::from_mode(0o300)).unwrap();
        let refused = fs::File::open(folder).is_err();
        let result = log.append(b"second");
        fs::set_permissions(folder, permissions).unwrap();
        assert_eq!(fs::read(log.path()).unwrap(), b"first\nsecond\n");
        if refused {
            assert!(matches!(result, Err(OplogError::Io { path, .. }) if path == folder));
        } else {
            result.unwrap();
        }
    }
}
