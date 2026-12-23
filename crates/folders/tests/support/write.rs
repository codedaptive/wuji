use super::Fixture;
use std::path::Path;
use wuji_api::FileSystem;

pub fn write(f: &Fixture, folder: &Path, name: &str, bytes: &[u8]) {
    f.files.write_whole(&folder.join(name), bytes).unwrap();
}
