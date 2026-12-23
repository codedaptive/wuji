// codechi:test zit
use super::maintenance_support::{caller, records, Removal, ACTOR, BRANCH, SNAP};
use super::set_aside::gone;
use crate::support::{folder_log, set_ref};
use folders::Dropped;
use wuji_api::{GitFolder, GitRefs};
use wuji_types::{Oid, OpPhase};

#[test]
fn force_remove_zero_head() {
    let mut failures = Vec::new();
    for (saved, branch_present) in [(true, true), (false, true), (false, false)] {
        let row = format!("saved={saved}, branch_present={branch_present}");
        let outcome = std::panic::catch_unwind(|| {
            let m = Removal::new();
            m.snapshot();
            if !branch_present {
                set_ref(m.f.git, BRANCH, Some(&m.f.head), &Oid::parse(&"0".repeat(40)).unwrap());
            }
            m.f.git.zero_head(&m.folder).unwrap();
            let listed = m.f.git.worktree_list().unwrap().into_iter()
                .find(|w| w.path == m.folder).unwrap_or_else(|| panic!("{row}: folder not listed"));
            assert_eq!(listed.branch, None, "{row}");
            assert_eq!(listed.head, None, "{row}");
            assert!(listed.detached, "{row}");

            let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
                m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, saved, ACTOR, crate::FOLDERS_WAIT
            )).unwrap_or_else(|error| panic!("{row}: force refused {error:?}"));
            let op = records(&m.f).into_iter()
                .find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
            let prefix = format!("refs/wuji/dropped/red/one/{}", op.op_id);
            let branch = branch_present.then(|| format!("{prefix}/branch"));
            let snapshot = format!("{prefix}/snapshot");
            assert_eq!(dropped, Dropped::Kept {
                branch: branch.clone(), snapshot: Some(snapshot.clone()),
            }, "{row}");
            if let Some(branch) = branch {
                assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone()), "{row}");
            }
            assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(m.f.head.clone()), "{row}");
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "{row}");
            assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None, "{row}");
            assert!(gone(&m.f, &m.folder), "{row}");
            assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty(), "{row}");
        });
        if outcome.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
