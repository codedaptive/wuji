use super::drop::snapshot;
use super::maintenance_support::{caller, refs, Removal, ACTOR, BRANCH, SNAP};
use crate::support::{run, write};
use folders::Dropped;

#[test]
fn remove_content_force_unsaved_unjoined_keeps_branch_and_snapshot() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"committed request work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "unjoined request"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    write(&m.folder, "kit/zone/unsaved", b"unsaved work\n");
    let snap = snapshot(&m, &tip);
    let result = caller(&m.f.git, &m.f.common, || {
        folders::force_remove_set_aside(&m.f.git, &m.folder, false, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)
    });
    assert!(result.is_ok(), "{result:?}");
    let (dropped, aside) = result.unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: Some(snapshot) } = dropped else {
        panic!("force must keep branch and snapshot");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(snapshot, format!("{}/snapshot", branch.strip_suffix("/branch").unwrap()));
    let kept: Vec<_> = refs(&m.f.git).into_keys()
        .filter(|name| name.starts_with("refs/wuji/dropped/red/one/"))
        .collect();
    assert_eq!(kept, vec![branch.clone(), snapshot.clone()]);
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(tip));
    assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(snap));
    assert_eq!(run(&m.f.git, &["show", &format!("{snapshot}:kit/zone/unsaved")]), b"unsaved work\n");
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(!m.folder.exists());
    assert_eq!(aside.len(), 1);
    assert!(aside[0].path.join("kit/zone/unsaved").exists());
    assert!(folders::finish_set_aside(&aside).is_empty());
    assert!(!aside[0].path.exists());
    assert!(!aside[0].file.exists());
}

#[cfg(unix)]
#[test]
fn remove_content_force_through_symlinked_parent() {
    let m = Removal::new();
    let link = m.f.repo.path.join("parent-link");
    std::os::unix::fs::symlink(&m.f.repo.path, &link).unwrap();
    let result = caller(&m.f.git, &m.f.common, || {
        folders::force_remove_set_aside(&m.f.git, &link.join("removable"), true, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)
    });
    assert!(result.is_ok(), "{result:?}");
    let (dropped, aside) = result.unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: None } = dropped else {
        panic!("force must keep the branch");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(!m.folder.exists());
    assert_eq!(aside.len(), 1);
    assert!(folders::finish_set_aside(&aside).is_empty());
    assert!(!aside[0].path.exists());
}
