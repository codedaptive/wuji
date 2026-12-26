use std::path::Path;
use std::time::Duration;

use gitio::Git;
use wuji_api::GitRepo;
use wuji_system::System;

use super::{move_old_state, run_in, ShellIo};
use verbs::report::Report;

pub fn run(argv: &[String], cwd: &Path, folders_wait: Duration) -> (Report, bool) {
    let io = ShellIo {
        read_version: &|| Git::new(cwd).version(),
        move_old_state: &move_old_state,
        read_folder: &crate::folder_context_at,
        read_common: &|dir| Git::new(dir).common_dir(),
        fs: &System,
        folders_wait,
    };
    run_in(argv, cwd, &io)
}
