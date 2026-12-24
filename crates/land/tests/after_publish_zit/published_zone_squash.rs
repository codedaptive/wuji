// codechi:test zit
use git_memory::GitMemory;
use land::{published_zone_squash, AfterPublishError, LandRefs, SquashError};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{Oid, RefUpdate, UpdateRefsOutcome};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    let update = RefUpdate { refname: name.into(), new: oid.clone(), old: git.read_ref(name).unwrap() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn published_zone_squash_cases() {
    for case in ["published", "hotfix", "request", "missing zone", "unrelated", "missing origin"] {
        let git = GitMemory::new("/repo");
        let base = commit(&git, &[], "base\n");
        let source = commit(&git, &[base.clone()], "zone work\n");
        let message = match case {
            "hotfix" => "hotfix\n".to_string(),
            "request" => format!("request\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\nWuji-Squash-Request: req\n"),
            _ => format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"),
        };
        let squash = commit(&git, &[base.clone()], &message);
        let tip = if case == "unrelated" { commit(&git, &[], "unrelated\n") } else { source };
        if case != "missing origin" { set(&git, "refs/heads/main", &squash); }
        if case != "missing zone" { set(&git, "refs/heads/zone/land", &tip); }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let answer = published_zone_squash(&git, &refs, "land");
        match case {
            "published" => assert_eq!(answer.unwrap(), Some(squash), "{case}"),
            "missing origin" => assert!(matches!(answer, Err(AfterPublishError::Squash(SquashError::RefMissing { refname })) if refname == "refs/heads/main")),
            _ => assert_eq!(answer.unwrap(), None, "{case}"),
        }
    }
}

#[test]
fn published_zone_squash_finds_the_oldest_held_source() {
    for held in [0, 1, 2] {
        let git = GitMemory::new("/repo");
        let base = commit(&git, &[], "base\n");
        let a1 = commit(&git, &[base.clone()], "first\n");
        let a2 = commit(&git, &[a1.clone()], "second\n");
        let a3 = commit(&git, &[a2.clone()], "third\n");
        let first = commit(&git, &[base.clone()], &format!("first squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a1}\n"));
        let second = commit(&git, &[first.clone()], &format!("second squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a2}\n"));
        let origin = commit(&git, &[second], &format!("third squash\n\nWuji-Zone: land\nWuji-Squash-Of: {a3}\n"));
        let tip = commit(&git, &[base], "other work\n");
        set(&git, "refs/heads/main", &origin);
        set(&git, "refs/heads/zone/land", &tip);
        if held >= 1 { set(&git, &format!("refs/wuji/replayed/land/{a1}"), &tip); }
        if held >= 2 { set(&git, &format!("refs/wuji/replayed/land/{a2}"), &tip); }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let expected = if held == 0 { None } else { Some(first) };
        assert_eq!(published_zone_squash(&git, &refs, "land").unwrap(), expected, "held={held}");
    }
}
