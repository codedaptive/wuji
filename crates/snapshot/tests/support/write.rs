use super::Fixture;
use wuji_api::FileSystem;

pub fn write(f: &Fixture, name: &str, bytes: &[u8]) {
    f.files.write_whole(&f.top.join(name), bytes).unwrap();
}
