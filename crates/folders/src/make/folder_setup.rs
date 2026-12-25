use std::path::PathBuf;

use wuji_api::FileSystem;

use wuji_types::SweepEstimate;

pub struct FolderSetup<'a, G: ?Sized> {
    pub git: &'a G,
    pub path: PathBuf,
    pub floor_bytes: u64,
    pub sweep: SweepEstimate,
    pub fs: &'a dyn FileSystem,
    pub actor: String,
}
