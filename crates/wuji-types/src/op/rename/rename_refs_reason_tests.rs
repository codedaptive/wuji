// codechi:test zut
use crate::RENAME_REFS_REASON;

#[test]
fn rename_refs_reason_names_both_moves() {
    assert_eq!(
        RENAME_REFS_REASON,
        "the rename's move: refs/mortar/* and refs/mortar-backup/* to refs/wuji/* and refs/wuji-backup/*"
    );
}
