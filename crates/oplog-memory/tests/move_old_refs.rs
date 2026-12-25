// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::PathBuf;
use wuji_api::{GitRefs, LogOps};
use wuji_types::RenameError;

#[test]
fn move_old_refs() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let log = LogMemory::new(&git);
    assert_eq!(log.move_old_refs("ccwuji").unwrap(), None);
    assert!(log.read_op_log().unwrap().records.is_empty());
    assert!(git.list_refs("refs/wuji/").unwrap().is_empty());
    assert!(git.list_refs("refs/mortar/").unwrap().is_empty());
    log.set_old_folder(Some(PathBuf::from("mortar")));
    assert!(matches!(log.move_old_refs("ccwuji"),
        Err(RenameError::FolderNotMoved { old }) if old == std::path::Path::new("mortar")));
    log.set_old_folder(None);
    assert_eq!(log.move_old_refs("ccwuji").unwrap(), None);
    assert!(log.read_op_log().unwrap().records.is_empty());
}
