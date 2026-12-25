use std::ffi::OsString;
use std::path::PathBuf;

use super::Scratch;

pub struct World {
    pub root: PathBuf,
    pub work: PathBuf,
    pub base: String,
    pub path: OsString,
    pub tmp: Scratch,
    pub(super) scratch: Scratch,
}
