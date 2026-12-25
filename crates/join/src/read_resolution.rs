use wuji_api::FileSystem;
use crate::resolution::decode_resolution::decode_resolution;
use crate::resolution::resolution_path::resolution_path;
use wuji_types::Oid;
use std::path::Path;

pub(crate) fn read_resolution(fs: &dyn FileSystem, common_dir: &Path, name: &str) -> Option<Oid> {
    let bytes = fs.read(&resolution_path(common_dir, name)).ok()??;
    decode_resolution(&String::from_utf8(bytes).ok()?)
}
