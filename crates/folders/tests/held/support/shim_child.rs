use super::GIT_WORDS;
use std::path::Path;
use std::process::Command;

pub fn shim_child(entry: &str, dir: &Path, body: &[u8]) -> Command {
    std::fs::create_dir_all(dir).unwrap();
    testkit::write_git_path_shim(dir, &[GIT_WORDS, body].concat()).unwrap();
    let mut child = testkit::test_child(entry).unwrap();
    child.env("PATH", testkit::path_with_first(dir));
    child
}
