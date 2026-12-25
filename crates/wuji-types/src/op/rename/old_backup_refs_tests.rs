// codechi:test zut
use crate::OLD_BACKUP_REFS;

#[test]
fn old_backup_refs_is_the_mortar_backup_prefix() {
    assert_eq!(OLD_BACKUP_REFS, "refs/mortar-backup/");
}
