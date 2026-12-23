// codechi:test rit
use crate::support::folder_log;
use super::maintenance_support::{caller, Removal, ACTOR, BRANCH, SNAP};
use crate::support::{run, write};
use folders::Dropped;
use wuji_system::System;

#[test]
fn force_remove_zero_head() {
    let mut failures = Vec::new();
    for (saved, branch_present) in [(true, true), (false, true), (false, false)] {
        let row = format!("saved={saved}, branch_present={branch_present}");
        let outcome = std::panic::catch_unwind(|| {
            let m = Removal::new();
            if !branch_present {
                run(&m.f.git, &["update-ref", "-d", BRANCH]);
                m.snapshot();
            }
            assert!(m.git_dir.join("gitdir").is_file(), "{row}: not a worktree admin directory");
            write(&m.git_dir, "HEAD", b"0000000000000000000000000000000000000000\n");
            let result = caller(&m.f.git, &m.f.common, || {
                folders::force_remove_set_aside(&m.f.git, folder_log!(m.f), &System, &m.folder, saved, ACTOR, crate::FOLDERS_WAIT)
            });
            let (dropped, aside) = result.unwrap_or_else(|error| panic!("{row}: force refused {error:?}"));
            let Dropped::Kept { branch, snapshot } = dropped else {
                panic!("{row}: force must keep the work");
            };
            let kept = if branch_present {
                branch.as_ref().unwrap_or_else(|| panic!("{row}: branch not kept"))
            } else {
                assert!(branch.is_none(), "{row}: absent branch was kept");
                snapshot.as_ref().unwrap_or_else(|| panic!("{row}: snapshot not kept"))
            };
            assert!(kept.starts_with("refs/wuji/dropped/red/one/"), "{row}: {kept}");
            assert!(kept.ends_with(if branch_present { "/branch" } else { "/snapshot" }), "{row}: {kept}");
            assert_eq!(m.f.git.read_ref(kept).unwrap(), Some(m.f.head.clone()), "{row}");
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "{row}");
            assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None, "{row}");
            assert!(!m.folder.exists(), "{row}: folder still exists");
            assert!(folders::finish_set_aside(&System, &aside).is_empty(), "{row}");
        });
        if outcome.is_err() {
            failures.push(row);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
