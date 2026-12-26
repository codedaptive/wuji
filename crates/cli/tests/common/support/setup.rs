use folders::FolderSetup;
use gitio::Git;
use std::path::Path;
use wuji_system::System;
use wuji_types::SweepEstimate;

pub fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a, Git> {
    FolderSetup { git, path: path.into(), floor_bytes: 0, sweep: SweepEstimate { bytes: 0, reason: None }, fs: &System, actor: "validation-fixture".into() }
}
