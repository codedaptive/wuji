use wuji_types::{decide_group_run_end, GroupRunEnd};
use wuji_api::Runner;
use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

pub fn run_in_group<R: Runner + ?Sized>(
    runner: &R,
    program: &Path,
    args: &[OsString],
    folder: &Path,
    limit: Duration,
) -> GroupRunEnd {
    decide_group_run_end(runner.run(program, args, folder, limit))
}
