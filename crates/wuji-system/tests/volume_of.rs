// codechi:test zit
#[cfg(unix)]
mod support;

#[cfg(unix)]
#[test]
fn volume_of_names_the_device_a_path_lives_on() {
    use std::{fs, io::ErrorKind, os::unix::fs::MetadataExt, path::Path};
    use wuji_api::FileSystem;

    let owner = support::Owner::fresh();
    let folder = owner.root.join("folder");
    fs::create_dir(&folder).unwrap();
    let device = owner.system.volume_of(&owner.root).unwrap();
    assert_ne!(device, 0);
    assert_eq!(owner.system.volume_of(&folder).unwrap(), device);
    assert_eq!(owner.system.volume_of(Path::new("/dev")).unwrap(), fs::symlink_metadata("/dev").unwrap().dev());
    assert_eq!(owner.system.volume_of(&owner.root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}
