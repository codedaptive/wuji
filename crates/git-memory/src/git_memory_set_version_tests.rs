// codechi:test zut
use crate::GitMemory;
use std::path::Path;
use wuji_api::GitRepo;
use wuji_types::Version;

#[test]
fn set_version() {
    let git = GitMemory::new("repo");
    let other = git.at(Path::new("other"));
    for version in [
        Version { major: 2, minor: 30, patch: 1 },
        Version { major: 3, minor: 0, patch: 0 },
    ] {
        git.set_version(version);
        assert_eq!(git.version().unwrap(), version);
        assert_eq!(other.version().unwrap(), version);
    }
}
