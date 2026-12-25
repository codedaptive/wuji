// codechi:test zit
#![cfg(windows)]

mod support;
#[cfg(windows)]
#[path = "support/make_junction.rs"]
mod junction;

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use wuji_api::FileSystem;

#[test]
fn measure_tree_counts_a_junction_as_its_target_text_and_walks_nothing() {
    let outside = support::Owner::fresh();
    let kept = outside.root.join("kept.bin");
    fs::write(&kept, [0u8; 4096]).unwrap();
    fs::File::options()
        .write(true)
        .open(&kept)
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(10 * 365 * 24 * 3600))
        .unwrap();

    let owner = support::Owner::fresh();
    let own = owner.root.join("own.txt");
    fs::write(&own, b"abc").unwrap();
    fs::File::options().write(true).open(&own).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(946_684_800)).unwrap();
    let link = owner.root.join("link");
    owner.make_junction(&outside.root, &link);

    let size = owner.system.measure_tree(&owner.root, &[]).unwrap();
    assert_eq!(size.bytes, 3 + fs::read_link(&link).unwrap().as_os_str().len() as u64);
    let link_time = fs::symlink_metadata(&link).unwrap().modified().unwrap().duration_since(UNIX_EPOCH).unwrap().as_secs();
    assert_eq!(size.newest, Some(link_time));

    drop(owner);
    assert_eq!(fs::metadata(outside.root.join("kept.bin")).unwrap().len(), 4096);
}
