// codechi:test zut
use crate::GitMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, GitRepo};
use wuji_types::{BaselineQuery, RefUpdate, Version};

const TOP: &str = if cfg!(windows) { r"C:\repo" } else { "/repo" };
const OTHER: &str = if cfg!(windows) { r"C:\other" } else { "/other" };

#[test]
fn at() {
    let git = GitMemory::new(TOP);
    let other = git.at(Path::new(OTHER));
    assert_eq!(other.repo(), Path::new(OTHER));
    assert_eq!(git.repo(), Path::new(TOP));
    let blob = other.write_blob(b"shared").unwrap();
    let name = "refs/tags/shared";
    other.update_refs(&[RefUpdate { refname: name.into(), old: None, new: blob.clone() }]).unwrap();
    assert_eq!(git.read_ref(name).unwrap(), Some(blob.clone()));
    assert_eq!(git.object_bytes(&[blob]).unwrap(), vec![b"shared".to_vec()]);
}

#[test]
fn hooks_path() {
    let git = GitMemory::new(TOP);
    let expected = if cfg!(windows) { r"C:\repo\.git\hooks" } else { "/repo/.git/hooks" };
    for handle in [git.at(Path::new(OTHER)), git] {
        assert_eq!(handle.hooks_path().unwrap(), Path::new(expected), "{:?}", handle.repo());
    }
    let git = GitMemory::new(TOP);
    git.make_bare();
    let expected = if cfg!(windows) { r"C:\repo\hooks" } else { "/repo/hooks" };
    for handle in [git.at(Path::new(OTHER)), git] {
        assert_eq!(handle.hooks_path().unwrap(), Path::new(expected), "{:?}", handle.repo());
    }
}

#[test]
fn version() {
    assert_eq!(GitMemory::new(TOP).version().unwrap(), Version::FLOOR);
}

#[test]
fn output_chars() {
    let git = GitMemory::new(TOP);
    assert!(git.output_chars(Path::new(TOP), &BaselineQuery::Status { paths: vec![] }).is_err());
}
