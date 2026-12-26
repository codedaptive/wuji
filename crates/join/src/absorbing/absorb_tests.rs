// codechi:test zut
use super::{absorb, absorb_checkout};
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{GitError, JoinError, JoinRunError, Oid, RefUpdate, UpdateRefsOutcome};

const ZONE: &str = "refs/heads/zone/example";
const REQUEST: &str = "refs/heads/request/example";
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

fn refs(git: &GitMemory, held: &str, own: &str, base: &Oid, tip: &Oid) {
    let updates = [
        RefUpdate { refname: held.into(), old: None, new: base.clone() },
        RefUpdate { refname: own.into(), old: None, new: tip.clone() },
    ];
    assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn absorb_propagates_selection_and_planning_git_failures() {
    let rows = [
        ("selection", "first_parent_list", false),
        ("planning", "tree_entry_kind", false),
        ("checkout selection", "first_parent_list", true),
        ("checkout planning", "tree_entry_kind", true),
    ];
    for (name, method, checkout) in rows {
        let (held, own) = if checkout { (PARENT, BRANCH) } else { (ZONE, REQUEST) };
        let git = GitMemory::new("repo");
        let base = commit(&git, &[], "base", &[("file", "base\n")]);
        let tip = commit(&git, &[&base], "change", &[("file", "changed\n")]);
        let folder = tree(&git, &[("file", "fixed\n")]);
        refs(&git, held, own, &base, &tip);
        let log = LogMemory::new(&git);
        let failure = GitError::refusal(vec![], format!("{name} failed"));
        git.fail_once(method, failure.clone());
        let paths = ["file".to_string()];
        let answer = if checkout {
            absorb_checkout(&git, &log, PARENT, BRANCH, &base, &folder, &paths, "actor")
        } else {
            absorb(&git, &log, "example", REQUEST, &base, &folder, &paths, "actor")
        };
        assert!(matches!(answer, Err(JoinRunError::Git(error)) if error == failure), "{name}");
        assert_eq!(git.read_ref(own).unwrap(), Some(tip), "{name}");
        assert_eq!(git.read_ref(held).unwrap(), Some(base), "{name}");
        assert!(log.read_op_log().unwrap().records.is_empty(), "{name}");
    }
}

#[test]
fn absorb_refuses_a_parentless_home_during_rewrite() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "zone", &[("file", "zone\n")]);
    let tip = commit(&git, &[], "unrelated request", &[("file", "request\n")]);
    let folder = tree(&git, &[("file", "fixed\n")]);
    refs(&git, ZONE, REQUEST, &base, &tip);
    let log = LogMemory::new(&git);
    let answer = absorb(&git, &log, "example", REQUEST, &base, &folder, &["file".into()], "actor");
    assert!(matches!(answer, Err(JoinRunError::Replay(JoinError::RootCommit(id))) if id == tip));
    assert_eq!(git.read_ref(REQUEST).unwrap(), Some(tip));
    assert_eq!(git.read_ref(ZONE).unwrap(), Some(base));
    assert!(log.read_op_log().unwrap().records.is_empty());
}
