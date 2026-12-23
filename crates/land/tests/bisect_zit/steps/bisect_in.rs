use super::refs;
use crate::history::History;
use gitio::Git;
use wuji_system::System;
use land::{bisect, BisectError, BisectReport, TestCommand};
use std::time::Duration;

pub fn bisect_in(
    history: &History,
    last_pass: usize,
    command: &TestCommand,
    limit: Duration,
) -> Result<BisectReport, BisectError> {
    let git = Git::new(&history.repo.path);
    bisect(&git, &System, &refs(), &history.landings[last_pass], &history.landings[5], command, limit)
}
