use super::Fixture;
use wuji_api::FileSystem;

pub fn remove(f: &Fixture, name: &str) {
    assert!(f.files.remove_tree(&f.top.join(name)).unwrap(), "{name} was not on disk");
}
