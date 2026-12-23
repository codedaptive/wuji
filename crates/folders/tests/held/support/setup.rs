use folders::{FolderSetup, SweepEstimate};
use gitio::Git;
use std::path::Path;
use wuji_system::System;

pub fn setup<'a>(git: &'a Git, path: &Path) -> FolderSetup<'a, Git> {
    FolderSetup {
        git, path: path.to_owned(), floor_bytes: 0,
        sweep: SweepEstimate { bytes: 1234, reason: Some("fixture sweep estimate".into()) },
        fs: &System, actor: "folder-integration-caller".into(),
    }
}
