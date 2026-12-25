use std::path::PathBuf;

use folders::FolderSetup;
use gitio::Git;
use wuji_system::System;
use wuji_types::SweepEstimate;

use verbs::config::Config;

pub fn folder_setup_for<'a>(git: &'a Git, path: PathBuf, config: &Config, actor: &str) -> FolderSetup<'a, Git> {
    FolderSetup {
        git,
        path,
        floor_bytes: config.floor_bytes,
        sweep: SweepEstimate { bytes: 0, reason: Some("not measured by ccwuji folder".to_string()) },
        fs: &System,
        actor: actor.to_string(),
    }
}
