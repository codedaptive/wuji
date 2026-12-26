// codechi:test zut
use std::cell::RefCell;
use std::path::{Path, PathBuf};

use super::chain_base::chain_base as decide;
use crate::{GitError, Worktree};

#[test]
fn chain_base() {
    let root = PathBuf::from(if cfg!(windows) { r"C:\chain-base" } else { "/chain-base" });
    let absolute = root.join("hooks");
    let top = root.join("top");
    let store = root.join("store");
    let other = root.join("other");
    let alias = root.join("alias");
    let top_error = GitError { args: vec!["toplevel".into()], code: Some(11), stderr: "top".into() };
    let list_error = GitError { args: vec!["worktree-list".into()], code: Some(12), stderr: "list".into() };
    let git_error = GitError { args: vec!["git-dir".into()], code: Some(13), stderr: "git".into() };
    let common_error = GitError { args: vec!["common-dir".into()], code: Some(14), stderr: "common".into() };
    let bare = Worktree { path: store.clone(), bare: true, ..Worktree::default() };
    let non_bare = Worktree { path: top.clone(), ..Worktree::default() };
    let cases = [
        ("absolute", absolute.to_str().unwrap(), None, None, None, None, Ok(None), vec![]),
        ("rooted", "/hooks", None, None, None, None, Ok(None), vec![]),
        ("toplevel answers", "hooks", Some(Ok(top.clone())), None, None, None,
            Ok(Some(top.clone())), vec!["top"]),
        ("bare store", "hooks", Some(Err(top_error.clone())), Some(Ok(vec![bare.clone()])),
            Some(Ok(store.clone())), Some(Ok(store.clone())), Ok(Some(store.clone())),
            vec!["top", "list", "git", "common"]),
        ("linked worktree", "hooks", Some(Err(top_error.clone())), Some(Ok(vec![bare.clone()])),
            Some(Ok(other.clone())), Some(Ok(store.clone())), Err(top_error.clone()),
            vec!["top", "list", "git", "common"]),
        ("first entry not bare", "hooks", Some(Err(top_error.clone())),
            Some(Ok(vec![non_bare, bare.clone()])), None, None, Err(top_error.clone()), vec!["top", "list"]),
        ("worktree list fails", "hooks", Some(Err(top_error.clone())), Some(Err(list_error)),
            None, None, Err(top_error.clone()), vec!["top", "list"]),
        ("git dir fails", "hooks", Some(Err(top_error.clone())), Some(Ok(vec![bare.clone()])),
            Some(Err(git_error.clone())), None, Err(top_error.clone()), vec!["top", "list", "git"]),
        ("common dir fails", "hooks", Some(Err(top_error.clone())), Some(Ok(vec![bare.clone()])),
            Some(Ok(store.clone())), Some(Err(common_error.clone())), Err(top_error.clone()),
            vec!["top", "list", "git", "common"]),
        ("empty worktree list", "hooks", Some(Err(top_error.clone())), Some(Ok(vec![])),
            None, None, Err(top_error.clone()), vec!["top", "list"]),
        ("realpath alias", "hooks", Some(Err(top_error)),
            Some(Ok(vec![bare])), Some(Ok(alias.clone())), Some(Ok(store.clone())), Ok(Some(alias.clone())),
            vec!["top", "list", "git", "common"]),
    ];
    for (name, chain, top_answer, list_answer, git_answer, common_answer, expected, expected_reads) in cases {
        let reads = RefCell::new(Vec::new());
        let actual = decide(
            chain,
            || { reads.borrow_mut().push("top"); top_answer.unwrap_or_else(|| panic!("{name}: unexpected toplevel read")) },
            || { reads.borrow_mut().push("list"); list_answer.unwrap_or_else(|| panic!("{name}: unexpected worktree list read")) },
            || { reads.borrow_mut().push("git"); git_answer.unwrap_or_else(|| panic!("{name}: unexpected git dir read")) },
            || { reads.borrow_mut().push("common"); common_answer.unwrap_or_else(|| panic!("{name}: unexpected common dir read")) },
            |path: &Path| if path == alias { store.clone() } else { path.to_path_buf() },
        );
        assert_eq!(actual, expected, "{name}");
        assert_eq!(reads.into_inner(), expected_reads, "{name}: read order");
    }
}
