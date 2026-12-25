// codechi:test zut
use crate::NEW_BACKUP_REFS;

#[test]
fn new_backup_refs_is_the_wuji_backup_prefix() {
    assert_eq!(NEW_BACKUP_REFS, "refs/wuji-backup/");
}
