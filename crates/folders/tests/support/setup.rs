use super::Fixture;
use folders::FolderSetup;
use wuji_types::SweepEstimate;
use git_memory::GitMemory;
use std::path::Path;

pub fn setup<'a>(f: &'a Fixture, path: &Path) -> FolderSetup<'a, GitMemory> {
    FolderSetup {
        git: f.git, path: path.to_owned(), floor_bytes: 0,
        sweep: SweepEstimate { bytes: 1234, reason: Some("fixture sweep estimate".into()) },
        fs: &*f.files, actor: "folder-integration-caller".into(),
    }
}
