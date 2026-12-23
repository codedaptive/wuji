use super::Fixture;
use wuji_api::FileSystem;

pub fn read_file(f: &Fixture, name: &str) -> Option<Vec<u8>> {
    f.files.read(&f.top.join(name)).unwrap()
}
