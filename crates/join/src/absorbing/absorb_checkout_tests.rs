// codechi:test zut
use super::absorb_checkout;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{GitError, JoinRunError, Oid, RefUpdate, UpdateRefsOutcome};

const PARENT: &str = "refs/heads/topic";
const BRANCH: &str = "refs/heads/topic-fix";

fn tree(git: &GitMemory, files: &[(&str, &str)]) -> Oid {
    let entries: Vec<_> = files.iter().map(|(path, text)| {
        (path.to_string(), git.write_blob(text.as_bytes()).unwrap())
    }).collect();
    git.tree_of_files(&entries).unwrap()
}

fn commit(git: &GitMemory, parents: &[&Oid], message: &str, files: &[(&str, &str)]) -> Oid {
    let parents: Vec<_> = parents.iter().copied().cloned().collect();
    git.commit_tree(&tree(git, files), &parents, message, None, None).unwrap()
}

#[test]
fn absorb_checkout_propagates_selection_and_planning_git_failures() {
    for (name, method) in [("selection", "first_parent_list"), ("planning", "tree_entry_kind")] {
        let git = GitMemory::new("repo");
        let base = commit(&git, &[], "base", &[("file", "base\n")]);
        let tip = commit(&git, &[&base], "change", &[("file", "changed\n")]);
        let folder = tree(&git, &[("file", "fixed\n")]);
        let updates = [
            RefUpdate { refname: PARENT.into(), old: None, new: base.clone() },
            RefUpdate { refname: BRANCH.into(), old: None, new: tip.clone() },
        ];
        assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
        let log = LogMemory::new(&git);
        let failure = GitError::refusal(vec![], format!("{name} failed"));
        git.fail_once(method, failure.clone());
        let answer = absorb_checkout(&git, &log, PARENT, BRANCH, &base, &folder, &["file".into()], "actor");
        assert!(matches!(answer, Err(JoinRunError::Git(error)) if error == failure), "{name}");
        assert_eq!(git.read_ref(BRANCH).unwrap(), Some(tip), "{name}");
        assert_eq!(git.read_ref(PARENT).unwrap(), Some(base), "{name}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{name}");
    }
}
