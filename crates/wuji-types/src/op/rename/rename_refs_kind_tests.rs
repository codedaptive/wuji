// codechi:test zut
use crate::RENAME_REFS_KIND;

#[test]
fn rename_refs_kind_is_rename_refs() {
    assert_eq!(RENAME_REFS_KIND, "rename-refs");
}
