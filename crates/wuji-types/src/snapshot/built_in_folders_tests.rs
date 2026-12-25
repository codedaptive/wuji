// codechi:test zut
use crate::BUILT_IN_FOLDERS;

#[test]
fn built_in_folders_are_target_node_modules_and_build_in_order() {
    assert_eq!(BUILT_IN_FOLDERS, ["target", "node_modules", ".build"]);
}
