// codechi:test zit
use join::{paused_join, PausedJoin};
use std::path::{Path, PathBuf};
use system_memory::Memory;
use wuji_api::FileSystem;
use wuji_types::{JoinRunError, Oid};

const GIT_DIR: &str = "/wuji-paused-join/.git";

fn state() -> PathBuf {
    Path::new(GIT_DIR).join("wuji-join.json")
}

#[test]
fn no_state_file_answers_none() {
    let fs = Memory::new();
    let result = paused_join(&fs, Path::new(GIT_DIR));
    assert!(matches!(&result, Ok(None)), "{result:?}");
}

#[test]
fn a_valid_state_answers_its_commit_and_this_rounds_files() {
    let fs = Memory::new();
    let text = concat!(
        "{\"request_ref\":\"refs/heads/request/r1\",",
        "\"request_tip\":\"1111111111111111111111111111111111111111\",",
        "\"onto\":\"2222222222222222222222222222222222222222\",",
        "\"replayed_tip\":\"3333333333333333333333333333333333333333\",",
        "\"commit\":\"4444444444444444444444444444444444444444\",",
        "\"tree\":\"5555555555555555555555555555555555555555\",",
        "\"remaining\":[],\"files\":[\"src/a.rs\"],\"all_files\":[\"old/c.md\",\"src/a.rs\"],",
        "\"files_written\":false,\"rebased_to\":null,\"folder_tree\":null}\n",
    );
    fs.write_whole(&state(), text.as_bytes()).unwrap();
    let expected = PausedJoin {
        commit: Oid::parse("4444444444444444444444444444444444444444").unwrap(),
        request_tip: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        files: vec![PathBuf::from("src/a.rs")],
    };
    assert_eq!(paused_join(&fs, Path::new(GIT_DIR)).unwrap(), Some(expected));
}

#[test]
fn a_corrupt_state_is_state_corrupt_and_kept() {
    let fs = Memory::new();
    let bytes = b"{\"request_ref\":1}\n";
    fs.write_whole(&state(), bytes).unwrap();
    let result = paused_join(&fs, Path::new(GIT_DIR));
    assert!(matches!(&result, Err(JoinRunError::StateCorrupt { path, .. }) if *path == state()), "{result:?}");
    assert_eq!(fs.read(&state()).unwrap().unwrap(), bytes);
}

#[test]
fn a_non_utf8_state_is_state_read() {
    let fs = Memory::new();
    fs.write_whole(&state(), &[0xff, 0xfe, b'{']).unwrap();
    let result = paused_join(&fs, Path::new(GIT_DIR));
    assert!(matches!(&result, Err(JoinRunError::StateRead { path, .. }) if *path == state()), "{result:?}");
}

#[test]
fn a_directory_in_place_of_the_state_is_state_read() {
    let fs = Memory::new();
    fs.create_dir_all(&state()).unwrap();
    let result = paused_join(&fs, Path::new(GIT_DIR));
    assert!(matches!(&result, Err(JoinRunError::StateRead { path, .. }) if *path == state()), "{result:?}");
}
