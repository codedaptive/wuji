use std::path::PathBuf;

use wuji_api::FileSystem;

use crate::plan::SweepEstimate;

pub struct FolderSetup<'a, G: ?Sized> {
    pub git: &'a G,
    pub path: PathBuf,
    pub floor_bytes: u64,
    pub sweep: SweepEstimate,
    pub fs: &'a dyn FileSystem,
    pub actor: String,
}
