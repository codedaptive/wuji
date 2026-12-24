// codechi:test zit
mod support;

use wuji_api::FileSystem;

#[test]
fn free_bytes_reports_space_on_the_folders_volume() {
    let owner = support::Owner::fresh();
    assert!(owner.system.free_bytes(&owner.root).unwrap() > 0);
    assert!(owner.system.free_bytes(&owner.root.join("missing")).is_err());
}
