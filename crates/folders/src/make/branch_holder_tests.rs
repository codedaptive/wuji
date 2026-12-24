// codechi:test zut

use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::Worktree;

use super::branch_holder;

fn worktree(path: &str, branch: Option<&str>) -> Worktree {
    Worktree {
        path: PathBuf::from(path),
        branch: branch.map(str::to_string),
        detached: branch.is_none(),
        ..Default::default()
    }
}

fn list() -> Vec<Worktree> {
    vec![
        worktree("/repo", Some("refs/heads/main")),
        worktree("/wt/detached", None),
        worktree("/wt/folders", Some("refs/heads/zone/folders")),
    ]
}

#[test]
fn names_the_worktree_holding_the_branch() {
    let held = branch_holder(&system_memory::Memory::new(), &list(), "refs/heads/zone/folders", Path::new("/wt/new"));
    assert_eq!(held, Some(PathBuf::from("/wt/folders")));
}

#[test]
fn none_when_no_worktree_has_the_branch() {
    assert_eq!(branch_holder(&system_memory::Memory::new(), &list(), "refs/heads/zone/join", Path::new("/wt/new")), None);
}

#[test]
fn the_folder_itself_does_not_hold_it() {
    let fs = system_memory::Memory::new();
    fs.create_dir_all(Path::new("/wt/folders")).unwrap();
    fs.make_link(Path::new("/wt"), Path::new("/w"));
    assert_eq!(branch_holder(&fs, &list(), "refs/heads/zone/folders", Path::new("/w/folders")), None);
}

#[test]
fn a_short_name_matches_no_full_ref() {
    assert_eq!(branch_holder(&system_memory::Memory::new(), &list(), "zone/folders", Path::new("/wt/new")), None);
}

#[test]
fn an_empty_list_holds_nothing() {
    assert_eq!(branch_holder(&system_memory::Memory::new(), &[], "refs/heads/main", Path::new("/wt/new")), None);
}

#[test]
fn a_link_to_the_holding_worktree_is_the_folder_itself() {
    let fs = system_memory::Memory::new();
    fs.create_dir_all(Path::new("/wt/folders")).unwrap();
    fs.make_link(Path::new("/wt/folders"), Path::new("/alias"));
    assert_eq!(branch_holder(&fs, &list(), "refs/heads/zone/folders", Path::new("/alias")), None);
}

#[test]
fn a_holding_worktree_listed_by_its_link_is_the_folder_itself() {
    let fs = system_memory::Memory::new();
    fs.create_dir_all(Path::new("/wt/folders")).unwrap();
    fs.make_link(Path::new("/wt/folders"), Path::new("/alias"));
    let worktrees = vec![worktree("/alias", Some("refs/heads/zone/folders"))];
    assert_eq!(branch_holder(&fs, &worktrees, "refs/heads/zone/folders", Path::new("/wt/folders")), None);
}
